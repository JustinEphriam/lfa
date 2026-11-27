pub const TOK_WS: u8 = 0;
pub const TOK_NL: u8 = 1;
pub const TOK_CODE: u8 = 2;
pub const TOK_IDENT: u8 = 3;

pub const STATE_NONE: u8 = 0;
pub const STATE_CODE: u8 = 1;
pub const STATE_COMMENT: u8 = 2;

pub const TMPL_MAX_DEPTH: usize = 32;
pub const KW_TABLE_SIZE: usize = 512;
pub const KW_TABLE_MASK: usize = 511;
pub const MAX_KW_COUNT: usize = 128;

pub const AVX2_ASCII_LUT_HI: [i8; 32] = [
    0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, -0x80, 0, 0, 0, 0, 0, 0, 0, 0,
    0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, -0x80, 0, 0, 0, 0, 0, 0, 0, 0,
];

pub struct ParseResult<'a> {
    pub keyword_counts: &'a mut [i64],
    pub total_keywords: i64,
    pub lines_processed: i64,
    pub code_lines: i64,
    pub comment_lines: i64,
    pub blank_lines: i64,
}

#[derive(Clone, Copy)]
pub enum SpecialAction {
    None,
    LineComment,
    LineCommentCur,
    DoubleByteLineComment(u8),
    CSlash,
    CBlockOnly,
    SplicedCSlash,
    NestedCSlash,
    NestedBlock2(u8, u8, u8),
    Block2(u8, u8, u8),
    BlockUntilByte(u8),
    HtmlComment,
    Quoted(u8),
    TripleOrQuoted(u8),
    CharOrLifetime,
    CppApostrophe,
    RawQuoted(u8),
    Custom,
}

pub type SpecialFn = fn(u8, &Spec, &[u8], usize, &mut u8, &mut ParseResult<'_>) -> usize;
pub type IdentFn = fn(&Spec, &[u8], usize, usize, &mut u8, &mut ParseResult<'_>) -> (usize, bool);
pub type LineStartFn = fn(&[u8], usize, &mut u8, &mut ParseResult<'_>) -> usize;

pub struct Spec {
    pub keywords: &'static [&'static str],
    pub kw_lens: [u8; MAX_KW_COUNT],
    pub kw_table: [u8; KW_TABLE_SIZE],
    pub kw_min_len: usize,
    pub kw_max_len: usize,
    pub token_kind: [u8; 256],
    pub token_lut_lo: [i8; 32],
    pub actions: [SpecialAction; 16],
    pub caseless: bool,
    pub has_dollar_ident: bool,
    pub supports_templates: bool,
    pub custom_special: Option<SpecialFn>,
    pub handle_ident: Option<IdentFn>,
    pub handle_line_start: Option<LineStartFn>,
}

#[inline(always)]
fn fnv1a_bytes(bytes: &[u8], caseless: bool) -> u32 {
    let mut h: u32 = 2166136261;
    for &b in bytes {
        let c = if caseless { b.to_ascii_lowercase() } else { b };
        h ^= c as u32;
        h = h.wrapping_mul(16777619);
    }
    h
}

impl Spec {
    pub fn new(
        keywords: &'static [&'static str],
        specials: &[(u8, u8, SpecialAction)],
        caseless: bool,
        has_dollar_ident: bool,
        supports_templates: bool,
        custom_special: Option<SpecialFn>,
        handle_ident: Option<IdentFn>,
        handle_line_start: Option<LineStartFn>,
    ) -> Self {
        assert!(!keywords.is_empty() && keywords.len() <= MAX_KW_COUNT);
        let mut kw_lens = [0u8; MAX_KW_COUNT];
        let mut kw_table = [0u8; KW_TABLE_SIZE];
        let mut min_len = usize::MAX;
        let mut max_len = 0usize;

        for (i, &kw) in keywords.iter().enumerate() {
            let len = kw.len();
            assert!((2..=16).contains(&len));
            kw_lens[i] = len as u8;
            if len < min_len {
                min_len = len;
            }
            if len > max_len {
                max_len = len;
            }
            let mut slot = (fnv1a_bytes(kw.as_bytes(), caseless) as usize) & KW_TABLE_MASK;
            while kw_table[slot] != 0 {
                slot = (slot + 1) & KW_TABLE_MASK;
            }
            kw_table[slot] = (i + 1) as u8;
        }

        let mut token_kind = [TOK_CODE; 256];
        token_kind[b' ' as usize] = TOK_WS;
        token_kind[b'\t' as usize] = TOK_WS;
        token_kind[b'\r' as usize] = TOK_WS;
        token_kind[0x0b_usize] = TOK_WS;
        token_kind[0x0c_usize] = TOK_WS;
        token_kind[b'\n' as usize] = TOK_NL;
        let mut c = b'a';
        while c <= b'z' {
            token_kind[c as usize] = TOK_IDENT;
            c += 1;
        }
        let mut c = b'A';
        while c <= b'Z' {
            token_kind[c as usize] = TOK_IDENT;
            c += 1;
        }
        token_kind[b'_' as usize] = TOK_IDENT;

        let mut actions = [SpecialAction::None; 16];
        for &(byte, kind, action) in specials {
            assert!(byte != b'\n' && byte < 128 && kind >= TOK_CODE);
            token_kind[byte as usize] = kind;
            if kind > TOK_IDENT {
                assert!((kind as usize) < 16);
                actions[kind as usize] = action;
            }
        }

        let token_lut_lo = make_token_lut_lo(&token_kind);

        Self {
            keywords,
            kw_lens,
            kw_table,
            kw_min_len: min_len,
            kw_max_len: max_len,
            token_kind,
            token_lut_lo,
            actions,
            caseless,
            has_dollar_ident,
            supports_templates,
            custom_special,
            handle_ident,
            handle_line_start,
        }
    }
}

pub const fn make_token_kind(tok_ident: u8, specials: &[(u8, u8)]) -> [u8; 256] {
    assert!(tok_ident >= TOK_CODE);
    let mut table = [TOK_CODE; 256];
    table[b' ' as usize] = TOK_WS;
    table[b'\t' as usize] = TOK_WS;
    table[b'\r' as usize] = TOK_WS;
    table[0x0b_usize] = TOK_WS;
    table[0x0c_usize] = TOK_WS;
    table[b'\n' as usize] = TOK_NL;
    let mut c = b'a';
    while c <= b'z' {
        table[c as usize] = tok_ident;
        c += 1;
    }
    let mut c = b'A';
    while c <= b'Z' {
        table[c as usize] = tok_ident;
        c += 1;
    }
    table[b'_' as usize] = tok_ident;
    let mut i = 0;
    while i < specials.len() {
        let (byte, kind) = specials[i];
        assert!(byte != b'\n' && byte < 128 && kind >= TOK_CODE);
        table[byte as usize] = kind;
        i += 1;
    }
    table
}

pub const fn make_token_lut_lo(token_kind: &[u8; 256]) -> [i8; 32] {
    let mut lo16 = [0u8; 16];
    let mut b = 0usize;
    while b < 256 {
        let is_token = token_kind[b] > TOK_CODE || b == b'\n' as usize;
        if is_token {
            assert!(b < 128);
            lo16[b & 0x0F] |= 1u8 << (b >> 4);
        }
        b += 1;
    }
    let mut out = [0i8; 32];
    let mut i = 0usize;
    while i < 16 {
        out[i] = lo16[i] as i8;
        out[i + 16] = lo16[i] as i8;
        i += 1;
    }
    out
}

pub const fn make_ident_lut_lo(ident_cont: &[u8; 256]) -> [i8; 32] {
    let mut lo16 = [0u8; 16];
    let mut b = 0usize;
    while b < 256 {
        let is_ident = ident_cont[b] != 0;
        if is_ident {
            assert!(b < 128);
            lo16[b & 0x0F] |= 1u8 << (b >> 4);
        }
        b += 1;
    }
    let mut out = [0i8; 32];
    let mut i = 0usize;
    while i < 16 {
        out[i] = lo16[i] as i8;
        out[i + 16] = lo16[i] as i8;
        i += 1;
    }
    out
}

pub const IDENT_CONT: [u8; 256] = {
    let mut table = [0u8; 256];
    let mut c = b'a';
    while c <= b'z' {
        table[c as usize] = 1;
        c += 1;
    }
    let mut c = b'A';
    while c <= b'Z' {
        table[c as usize] = 1;
        c += 1;
    }
    let mut c = b'0';
    while c <= b'9' {
        table[c as usize] = 1;
        c += 1;
    }
    table[b'_' as usize] = 1;
    table
};

pub const IDENT_LUT_LO: [i8; 32] = make_ident_lut_lo(&IDENT_CONT);

pub const JS_IDENT_CONT: [u8; 256] = {
    let mut table = IDENT_CONT;
    table[b'$' as usize] = 1;
    table
};

pub const JS_IDENT_LUT_LO: [i8; 32] = make_ident_lut_lo(&JS_IDENT_CONT);

pub const JS_TOKEN_KIND_INTERP: [u8; 256] = {
    let mut table = make_token_kind(
        TOK_IDENT,
        &[
            (b'$', TOK_IDENT),
            (b'/', 4),
            (b'"', 5),
            (b'\'', 6),
            (b'`', 7),
        ],
    );
    table[b'{' as usize] = 8;
    table[b'}' as usize] = 9;
    table
};

pub const JS_TOKEN_INTERP_LUT_LO: [i8; 32] = make_token_lut_lo(&JS_TOKEN_KIND_INTERP);

#[inline(always)]
pub fn skip_non_tokens_with_lut_avx2(
    ptr: &[u8],
    mut i: usize,
    token_kind: &[u8; 256],
    lut_lo_arr: &[i8; 32],
) -> usize {
    debug_assert!(i <= ptr.len());
    #[cfg(target_feature = "avx2")]
    {
        use safe_arch::*;
        let lut_lo = m256i::from(*lut_lo_arr);
        let lut_hi = m256i::from(AVX2_ASCII_LUT_HI);
        let mask_0f = set_splat_i8_m256i(0x0F);
        let zero = zeroed_m256i();

        let (chunks, _) = ptr[i..].as_chunks::<32>();
        for &chunk in chunks {
            let v = m256i::from(chunk);
            let hi = shr_imm_u16_m256i::<4>(v) & mask_0f;
            let m_lo = shuffle_av_i8z_half_m256i(lut_lo, v);
            let m_hi = shuffle_av_i8z_half_m256i(lut_hi, hi);
            let hit = m_lo & m_hi;
            let is_zero = cmp_eq_mask_i8_m256i(hit, zero);
            let mask = !(move_mask_i8_m256i(is_zero) as u32);
            if mask != 0 {
                return i + mask.trailing_zeros() as usize;
            }
            i += 32;
        }
    }
    while i < ptr.len() && token_kind[ptr[i] as usize] <= TOK_CODE && ptr[i] != b'\n' {
        i += 1;
    }
    i
}

#[inline(always)]
pub fn skip_ident_cont_with_lut_avx2(
    ptr: &[u8],
    mut i: usize,
    ident_cont: &[u8; 256],
    lut_lo_arr: &[i8; 32],
) -> usize {
    debug_assert!(i <= ptr.len());
    #[cfg(target_feature = "avx2")]
    {
        use safe_arch::*;
        let lut_lo = m256i::from(*lut_lo_arr);
        let lut_hi = m256i::from(AVX2_ASCII_LUT_HI);
        let mask_0f = set_splat_i8_m256i(0x0F);
        let zero = zeroed_m256i();

        let (chunks, _) = ptr[i..].as_chunks::<32>();
        for &chunk in chunks {
            let v = m256i::from(chunk);
            let hi = shr_imm_u16_m256i::<4>(v) & mask_0f;
            let m_lo = shuffle_av_i8z_half_m256i(lut_lo, v);
            let m_hi = shuffle_av_i8z_half_m256i(lut_hi, hi);
            let hit = m_lo & m_hi;
            let is_non_ident = cmp_eq_mask_i8_m256i(hit, zero);
            let mask = move_mask_i8_m256i(is_non_ident) as u32;
            if mask != 0 {
                return i + mask.trailing_zeros() as usize;
            }
            i += 32;
        }
    }
    while i < ptr.len() && ident_cont[ptr[i] as usize] != 0 {
        i += 1;
    }
    i
}

#[inline(always)]
pub fn skip_ident_cont_avx2(ptr: &[u8], i: usize) -> usize {
    skip_ident_cont_with_lut_avx2(ptr, i, &IDENT_CONT, &IDENT_LUT_LO)
}

#[inline(always)]
pub fn skip_js_ident_cont_avx2(ptr: &[u8], i: usize) -> usize {
    skip_ident_cont_with_lut_avx2(ptr, i, &JS_IDENT_CONT, &JS_IDENT_LUT_LO)
}

#[inline(always)]
pub fn count_newlines_avx2(bytes: &[u8]) -> usize {
    #[cfg(target_feature = "avx2")]
    {
        use safe_arch::*;
        let target = set_splat_i8_m256i(b'\n' as i8);
        let zero = zeroed_m256i();
        let mut count = 0usize;
        let (chunks, remainder) = bytes.as_chunks::<32>();
        for block in chunks.chunks(255) {
            let mut acc = zeroed_m256i();
            for &chunk in block {
                let v = m256i::from(chunk);
                let cmp = cmp_eq_mask_i8_m256i(v, target);
                acc = sub_i8_m256i(acc, cmp);
            }
            let sad: [u64; 4] = sum_of_u8_abs_diff_m256i(acc, zero).into();
            count += (sad[0] + sad[1] + sad[2] + sad[3]) as usize;
        }
        for &b in remainder {
            if b == b'\n' {
                count += 1;
            }
        }
        count
    }
    #[cfg(not(target_feature = "avx2"))]
    {
        memchr::memchr_iter(b'\n', bytes).count()
    }
}

#[inline(always)]
pub fn find_byte_avx2(slice: &[u8], needle: u8) -> Option<usize> {
    #[cfg(target_feature = "avx2")]
    {
        use safe_arch::*;
        let target = set_splat_i8_m256i(needle as i8);
        let (chunks, remainder) = slice.as_chunks::<32>();
        let mut i = 0usize;
        for &chunk in chunks {
            let v = m256i::from(chunk);
            let cmp = cmp_eq_mask_i8_m256i(v, target);
            let mask = move_mask_i8_m256i(cmp) as u32;
            if mask != 0 {
                return Some(i + mask.trailing_zeros() as usize);
            }
            i += 32;
        }
        for (idx, &b) in remainder.iter().enumerate() {
            if b == needle {
                return Some(i + idx);
            }
        }
        None
    }
    #[cfg(not(target_feature = "avx2"))]
    {
        memchr::memchr(needle, slice)
    }
}

#[inline(always)]
pub fn find_star_slash(slice: &[u8]) -> Option<usize> {
    if slice.len() < 2 {
        return None;
    }
    #[cfg(target_feature = "avx2")]
    {
        use safe_arch::*;
        let stars = set_splat_i8_m256i(b'*' as i8);
        let slashes = set_splat_i8_m256i(b'/' as i8);
        let mut i = 0usize;
        let (chunks0, _) = slice[..slice.len() - 1].as_chunks::<32>();
        let (chunks1, _) = slice[1..].as_chunks::<32>();
        for (&c0_arr, &c1_arr) in chunks0.iter().zip(chunks1.iter()) {
            let c0 = m256i::from(c0_arr);
            let c1 = m256i::from(c1_arr);
            let eq_star = cmp_eq_mask_i8_m256i(c0, stars);
            let eq_slash = cmp_eq_mask_i8_m256i(c1, slashes);
            let mask = move_mask_i8_m256i(eq_star & eq_slash) as u32;
            if mask != 0 {
                return Some(i + mask.trailing_zeros() as usize);
            }
            i += 32;
        }
        while i + 1 < slice.len() {
            if slice[i] == b'*' && slice[i + 1] == b'/' {
                return Some(i);
            }
            i += 1;
        }
        None
    }
    #[cfg(not(target_feature = "avx2"))]
    {
        memchr::memmem::find(slice, b"*/")
    }
}

#[inline(always)]
pub fn kw_match_2_to_16(cand: &[u8], kw: &[u8]) -> bool {
    let n = cand.len();
    if n != kw.len() || !(2..=16).contains(&n) {
        return false;
    }
    if n >= 8 {
        let a1 = u64::from_ne_bytes(cand[..8].try_into().unwrap());
        let b1 = u64::from_ne_bytes(kw[..8].try_into().unwrap());
        let a2 = u64::from_ne_bytes(cand[n - 8..n].try_into().unwrap());
        let b2 = u64::from_ne_bytes(kw[n - 8..n].try_into().unwrap());
        ((a1 ^ b1) | (a2 ^ b2)) == 0
    } else if n >= 4 {
        let a1 = u32::from_ne_bytes(cand[..4].try_into().unwrap());
        let b1 = u32::from_ne_bytes(kw[..4].try_into().unwrap());
        let a2 = u32::from_ne_bytes(cand[n - 4..n].try_into().unwrap());
        let b2 = u32::from_ne_bytes(kw[n - 4..n].try_into().unwrap());
        ((a1 ^ b1) | (a2 ^ b2)) == 0
    } else {
        let a1 = u16::from_ne_bytes(cand[..2].try_into().unwrap());
        let b1 = u16::from_ne_bytes(kw[..2].try_into().unwrap());
        a1 == b1 && cand[n - 1] == kw[n - 1]
    }
}

#[inline(always)]
pub fn match_keyword(spec: &Spec, cand: &[u8]) -> Option<usize> {
    let n = cand.len();
    if n.wrapping_sub(spec.kw_min_len) > spec.kw_max_len - spec.kw_min_len {
        return None;
    }
    let mut slot = (fnv1a_bytes(cand, spec.caseless) as usize) & KW_TABLE_MASK;
    loop {
        let entry = spec.kw_table[slot];
        if entry == 0 {
            return None;
        }
        let idx = (entry - 1) as usize;
        if spec.kw_lens[idx] as usize == n {
            let kw = spec.keywords[idx].as_bytes();
            let matched = if spec.caseless {
                cand.eq_ignore_ascii_case(kw)
            } else {
                kw_match_2_to_16(cand, kw)
            };
            if matched {
                return Some(idx);
            }
        }
        slot = (slot + 1) & KW_TABLE_MASK;
    }
}

pub struct TemplateStack {
    pub depths: [u32; TMPL_MAX_DEPTH],
    pub len: usize,
}

impl TemplateStack {
    #[inline(always)]
    pub const fn new() -> Self {
        Self {
            depths: [0; TMPL_MAX_DEPTH],
            len: 0,
        }
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[inline(always)]
    pub fn open_brace(&mut self) {
        if self.len > 0 {
            self.depths[self.len - 1] += 1;
        }
    }

    #[inline(always)]
    pub fn close_brace(&mut self) -> bool {
        if self.len == 0 {
            return false;
        }
        let top = &mut self.depths[self.len - 1];
        if *top == 0 {
            self.len -= 1;
            true
        } else {
            *top -= 1;
            false
        }
    }
}

#[inline(always)]
fn scan_template_chunk(content: &[u8], mut i: usize) -> (usize, bool) {
    let len = content.len();
    while i < len {
        let Some(pos) = memchr::memchr3(b'`', b'\\', b'$', &content[i..]) else {
            return (len, false);
        };
        let p = i + pos;
        match content[p] {
            b'`' => return (p + 1, false),
            b'\\' => i = p + 2,
            _ => {
                if p + 1 < len && content[p + 1] == b'{' {
                    return (p + 2, true);
                }
                i = p + 1;
            }
        }
    }
    (len, false)
}

#[inline(always)]
pub fn skip_template(content: &[u8], start: usize, stack: &mut TemplateStack) -> usize {
    let mut i = start;
    loop {
        let (end, interp) = scan_template_chunk(content, i);
        if !interp {
            return end.min(content.len());
        }
        if stack.len < TMPL_MAX_DEPTH {
            stack.depths[stack.len] = 0;
            stack.len += 1;
            return end;
        }
        i = end;
    }
}

#[cfg(test)]
#[inline(always)]
pub fn skip_line_comment(content: &[u8], start_i: usize) -> usize {
    debug_assert!(start_i <= content.len());
    let content_len = content.len();
    let mut i = start_i;
    while i < content_len {
        let Some(pos) = find_byte_avx2(&content[i..], b'\n') else {
            return content_len;
        };
        let nl_idx = i + pos;
        let mut check = nl_idx;
        if check > start_i && content[check - 1] == b'\r' {
            check -= 1;
        }
        if check > start_i && content[check - 1] == b'\\' {
            i = nl_idx + 1;
            continue;
        }
        return nl_idx + 1;
    }
    content_len
}

#[inline(always)]
pub fn skip_literal(content: &[u8], start_i: usize, quote: u8) -> usize {
    assert!(start_i <= content.len());
    let content_len = content.len();
    let mut i = start_i;
    while i < content_len {
        let Some(pos) = find_byte_avx2(&content[i..], quote) else {
            return content_len;
        };
        i += pos;
        let mut escapes = 0usize;
        let mut j = i;
        while j > start_i && content[j - 1] == b'\\' {
            escapes += 1;
            j -= 1;
        }
        if (escapes & 1) == 0 {
            let res = i + 1;
            assert!(res <= content_len);
            return res;
        }
        i += 1;
    }
    content_len
}

#[inline(always)]
pub fn skip_triple_literal(content: &[u8], start_i: usize, quote: u8) -> usize {
    assert!(start_i <= content.len());
    let content_len = content.len();
    let mut i = start_i;
    while i + 2 < content_len {
        let Some(pos) = find_byte_avx2(&content[i..content_len - 2], quote) else {
            return content_len;
        };
        let q_idx = i + pos;
        if content[q_idx + 1] == quote && content[q_idx + 2] == quote {
            let mut escapes = 0usize;
            let mut j = q_idx;
            while j > start_i && content[j - 1] == b'\\' {
                escapes += 1;
                j -= 1;
            }
            if (escapes & 1) == 0 {
                let res = q_idx + 3;
                assert!(res <= content_len);
                return res;
            }
        }
        i = q_idx + 1;
    }
    content_len
}

#[inline(always)]
pub fn skip_html_comment(content: &[u8], start_i: usize) -> usize {
    assert!(start_i <= content.len());
    let content_len = content.len();
    let mut i = start_i;
    while i + 2 < content_len {
        let Some(pos) = find_byte_avx2(&content[i + 2..], b'>') else {
            return content_len;
        };
        let gt_idx = i + 2 + pos;
        if content[gt_idx - 2] == b'-' && content[gt_idx - 1] == b'-' {
            return gt_idx + 1;
        }
        i = gt_idx - 1;
    }
    content_len
}

#[inline(always)]
pub fn skip_nested_block_comment(content: &[u8], start_i: usize) -> usize {
    assert!(start_i <= content.len());
    let content_len = content.len();
    let Some(first_close) = find_star_slash(&content[start_i..]) else {
        return content_len;
    };
    let mut i = start_i;
    let first_end = start_i + first_close;
    let mut has_nested = false;
    let mut k = start_i;
    while k + 1 < first_end {
        let Some(pos) = find_byte_avx2(&content[k..first_end - 1], b'/') else {
            break;
        };
        if content[k + pos + 1] == b'*' {
            has_nested = true;
            break;
        }
        k += pos + 1;
    }
    if !has_nested {
        let res = first_end + 2;
        assert!(res <= content_len);
        return res;
    }

    let mut depth = 1usize;
    while i + 1 < content_len {
        let b0 = content[i];
        let b1 = content[i + 1];
        if b0 == b'/' && b1 == b'*' {
            depth += 1;
            i += 2;
        } else if b0 == b'*' && b1 == b'/' {
            depth -= 1;
            i += 2;
            if depth == 0 {
                assert!(i <= content_len);
                return i;
            }
        } else {
            i += 1;
        }
    }
    content_len
}

#[inline(always)]
pub fn skip_nested_2byte_comment(
    content: &[u8],
    start_i: usize,
    open0: u8,
    open1: u8,
    close0: u8,
    close1: u8,
) -> usize {
    assert!(start_i <= content.len());
    let content_len = content.len();
    let mut i = start_i;
    let mut depth = 1usize;
    while i + 1 < content_len {
        let b0 = content[i];
        let b1 = content[i + 1];
        if b0 == open0 && b1 == open1 {
            depth += 1;
            i += 2;
        } else if b0 == close0 && b1 == close1 {
            depth -= 1;
            i += 2;
            if depth == 0 {
                assert!(i <= content_len);
                return i;
            }
        } else {
            i += 1;
        }
    }
    content_len
}

#[inline(always)]
pub fn skip_non_nested_2byte_comment(content: &[u8], start_i: usize, close0: u8, close1: u8) -> usize {
    let content_len = content.len();
    let mut cur = start_i;
    while cur + 1 < content_len {
        if content[cur] == close0 && content[cur + 1] == close1 {
            return cur + 2;
        }
        cur += 1;
    }
    content_len
}

#[inline(always)]
pub fn handle_nested_2byte_comment(
    content: &[u8],
    i: usize,
    open: [u8; 2],
    close: [u8; 2],
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    if i + 1 < content.len() && content[i + 1] == open[1] {
        let end_i = skip_nested_2byte_comment(content, i + 2, open[0], open[1], close[0], close[1]);
        finish_block_comment(content, i + 2, end_i, line_state, acc)
    } else {
        *line_state |= STATE_CODE;
        i + 1
    }
}

pub fn skip_lisp_datum_with(content: &[u8], start_i: usize, datum_marker: u8) -> usize {
    let content_len = content.len();
    let mut p = start_i;
    let mut checkpoint = start_i;
    let mut rem_datums = 1usize;

    while rem_datums > 0 {
        loop {
            while p < content_len
                && (content[p] == b' '
                    || content[p] == b'\t'
                    || content[p] == b'\r'
                    || content[p] == b'\n')
            {
                p += 1;
            }
            if p >= content_len {
                return checkpoint;
            }
            let b = content[p];
            if b == b';' {
                if let Some(pos) = find_byte_avx2(&content[p + 1..], b'\n') {
                    p = p + 1 + pos;
                    continue;
                }
                return checkpoint;
            }
            if b == b'\'' || b == b'`' || (datum_marker == b'_' && b == b'^') {
                p += 1;
                continue;
            }
            if b == b',' {
                if p + 1 < content_len && content[p + 1] == b'@' {
                    p += 2;
                } else {
                    p += 1;
                }
                continue;
            }
            if b == b'#' && p + 1 < content_len {
                let next = content[p + 1];
                if next == datum_marker {
                    rem_datums += 1;
                    p += 2;
                    continue;
                }
                if next == b'\'' || next == b'`' || (datum_marker == b'_' && next == b'^') {
                    p += 2;
                    continue;
                }
                if next == b',' {
                    if p + 2 < content_len && content[p + 2] == b'@' {
                        p += 3;
                    } else {
                        p += 2;
                    }
                    continue;
                }
                if datum_marker == b'_' && next == b'?' {
                    if p + 2 < content_len && content[p + 2] == b'@' {
                        p += 3;
                    } else {
                        p += 2;
                    }
                    continue;
                }
                if datum_marker == b';' && next == b'|' {
                    p = skip_nested_2byte_comment(content, p + 2, b'#', b'|', b'|', b'#');
                    continue;
                }
                if next == b'(' || next == b'[' || next == b'{' || next == b'"' {
                    p += 1;
                }
            }
            break;
        }
        if p >= content_len || content[p] == b')' || content[p] == b']' || content[p] == b'}' {
            return checkpoint;
        }
        p = match content[p] {
            b'(' | b'[' | b'{' => {
                let mut depth = 1usize;
                let mut q = p + 1;
                while q < content_len && depth > 0 {
                    match content[q] {
                        b'(' | b'[' | b'{' => {
                            depth += 1;
                            q += 1;
                        }
                        b')' | b']' | b'}' => {
                            depth -= 1;
                            q += 1;
                        }
                        b'"' => {
                            q = skip_literal(content, q + 1, b'"');
                        }
                        b';' => {
                            if let Some(pos) = find_byte_avx2(&content[q + 1..], b'\n') {
                                q += 1 + pos;
                            } else {
                                q = content_len;
                                break;
                            }
                        }
                        b'#' if datum_marker == b';'
                            && q + 1 < content_len
                            && content[q + 1] == b'|' =>
                        {
                            q = skip_nested_2byte_comment(content, q + 2, b'#', b'|', b'|', b'#');
                        }
                        b'#' if q + 2 < content_len
                            && content[q + 1] == b'\\'
                            && content[q + 2] != b'\n' =>
                        {
                            q += 3;
                        }
                        b'\\' if q + 1 < content_len && content[q + 1] != b'\n' => {
                            q += 2;
                        }
                        b'|' if datum_marker == b';' => {
                            q += 1;
                            while q < content_len && content[q] != b'|' {
                                if content[q] == b'\\' && q + 1 < content_len {
                                    q += 2;
                                } else {
                                    q += 1;
                                }
                            }
                            if q < content_len {
                                q += 1;
                            }
                        }
                        _ => {
                            q += 1;
                        }
                    }
                }
                q
            }
            b'"' => skip_literal(content, p + 1, b'"'),
            b'|' if datum_marker == b';' => {
                let mut q = p + 1;
                while q < content_len && content[q] != b'|' {
                    if content[q] == b'\\' && q + 1 < content_len {
                        q += 2;
                    } else {
                        q += 1;
                    }
                }
                if q < content_len {
                    q += 1;
                }
                q
            }
            _ => {
                let mut q = p;
                if content[q] == b'#'
                    && q + 2 < content_len
                    && content[q + 1] == b'\\'
                    && content[q + 2] != b'\n'
                {
                    q += 3;
                } else if content[q] == b'\\' && q + 1 < content_len && content[q + 1] != b'\n' {
                    q += 2;
                }
                while q < content_len {
                    let b = content[q];
                    if b == b' '
                        || b == b'\t'
                        || b == b'\r'
                        || b == b'\n'
                        || b == b';'
                        || b == b'('
                        || b == b')'
                        || b == b'['
                        || b == b']'
                        || b == b'{'
                        || b == b'}'
                        || b == b'"'
                    {
                        break;
                    }
                    q += 1;
                }
                q
            }
        };
        checkpoint = p;
        rem_datums -= 1;
    }
    checkpoint
}

#[inline(always)]
pub fn skip_lisp_datum(content: &[u8], start_i: usize) -> usize {
    skip_lisp_datum_with(content, start_i, b';')
}

#[inline(always)]
pub fn skip_nested_plus_slash_comment(content: &[u8], start_i: usize) -> usize {
    skip_nested_2byte_comment(content, start_i, b'/', b'+', b'+', b'/')
}

#[inline(always)]
pub fn skip_nested_hash_bracket_comment(content: &[u8], start_i: usize) -> usize {
    skip_nested_2byte_comment(content, start_i, b'#', b'[', b']', b'#')
}

#[inline(always)]
pub fn skip_nested_hash_equal_comment(content: &[u8], start_i: usize) -> usize {
    skip_nested_2byte_comment(content, start_i, b'#', b'=', b'=', b'#')
}

#[inline(always)]
pub fn finish_line_comment(
    content: &[u8],
    body_start: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    *line_state |= STATE_COMMENT;
    if let Some(pos) = find_byte_avx2(&content[body_start..], b'\n') {
        if (*line_state & STATE_CODE) != 0 {
            acc.code_lines += 1;
        } else {
            acc.comment_lines += 1;
        }
        acc.lines_processed += 1;
        *line_state = STATE_NONE;
        body_start + pos + 1
    } else {
        content.len()
    }
}

#[inline(always)]
pub fn finish_block_comment(
    content: &[u8],
    body_start: usize,
    end_i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    *line_state |= STATE_COMMENT;
    let nl = count_newlines_avx2(&content[body_start..end_i]);
    if nl > 0 {
        if (*line_state & STATE_CODE) != 0 {
            acc.code_lines += 1;
            acc.comment_lines += (nl - 1) as i64;
        } else {
            acc.comment_lines += nl as i64;
        }
        acc.lines_processed += nl as i64;
        *line_state = STATE_COMMENT;
    }
    let mut next_i = end_i;
    while next_i < content.len()
        && (content[next_i] == b' ' || content[next_i] == b'\t' || content[next_i] == b'\r')
    {
        next_i += 1;
    }
    next_i
}

#[inline(always)]
pub fn handle_c_block_comment(
    content: &[u8],
    body_start: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    let end_i = match find_star_slash(&content[body_start..]) {
        Some(pos) => body_start + pos + 2,
        None => content.len(),
    };
    finish_block_comment(content, body_start, end_i, line_state, acc)
}

#[inline(always)]
pub fn handle_html_comment(
    content: &[u8],
    body_start: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    let end_i = skip_html_comment(content, body_start);
    finish_block_comment(content, body_start, end_i, line_state, acc)
}

#[inline(always)]
pub fn finish_spliced_line_comment(
    content: &[u8],
    body_start: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    let content_len = content.len();
    let mut i = body_start;
    *line_state |= STATE_COMMENT;
    loop {
        if let Some(pos) = find_byte_avx2(&content[i..], b'\n') {
            let nl_idx = i + pos;
            let mut prev = nl_idx;
            if prev > i && content[prev - 1] == b'\r' {
                prev -= 1;
            }
            if prev > i && content[prev - 1] == b'\\' {
                if (*line_state & STATE_CODE) != 0 {
                    acc.code_lines += 1;
                } else {
                    acc.comment_lines += 1;
                }
                acc.lines_processed += 1;
                *line_state = STATE_COMMENT;
                i = nl_idx + 1;
                continue;
            }
            if (*line_state & STATE_CODE) != 0 {
                acc.code_lines += 1;
            } else {
                acc.comment_lines += 1;
            }
            acc.lines_processed += 1;
            *line_state = STATE_NONE;
            return nl_idx + 1;
        } else {
            return content_len;
        }
    }
}

#[inline(always)]
pub fn handle_spliced_c_slash_comments(
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    let content_len = content.len();
    if i + 1 < content_len {
        let next = content[i + 1];
        if next == b'/' {
            return finish_spliced_line_comment(content, i + 2, line_state, acc);
        } else if next == b'*' {
            return handle_c_block_comment(content, i + 2, line_state, acc);
        }
    }
    *line_state |= STATE_CODE;
    i + 1
}

#[inline(always)]
pub fn handle_c_slash_comments(
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    let content_len = content.len();
    if i + 1 < content_len {
        let next = content[i + 1];
        if next == b'/' {
            return finish_line_comment(content, i + 2, line_state, acc);
        } else if next == b'*' {
            return handle_c_block_comment(content, i + 2, line_state, acc);
        }
    }
    *line_state |= STATE_CODE;
    i + 1
}

#[inline(always)]
pub fn handle_nested_c_slash_comments(
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    let content_len = content.len();
    if i + 1 < content_len {
        let next = content[i + 1];
        if next == b'/' {
            return finish_line_comment(content, i + 2, line_state, acc);
        } else if next == b'*' {
            let end_i = skip_nested_block_comment(content, i + 2);
            return finish_block_comment(content, i + 2, end_i, line_state, acc);
        }
    }
    *line_state |= STATE_CODE;
    i + 1
}

#[inline(always)]
pub fn handle_char_or_lifetime(content: &[u8], i: usize, line_state: &mut u8) -> usize {
    *line_state |= STATE_CODE;
    let content_len = content.len();
    if i + 1 >= content_len {
        return i + 1;
    }
    let next = content[i + 1];
    if next == b'\\' {
        if i + 2 < content_len && content[i + 2] != b'\n' {
            let mut p = i + 3;
            while p < content_len && content[p] != b'\n' {
                if content[p] == b'\'' {
                    return p + 1;
                }
                p += 1;
            }
        }
        return i + 1;
    }
    if next != b'\'' && next != b'\n' && i + 2 < content_len && content[i + 2] == b'\'' {
        return i + 3;
    }
    if next >= 0x80 {
        let max_end = (i + 5).min(content_len);
        let mut p = i + 2;
        while p < max_end && content[p] >= 0x80 {
            p += 1;
        }
        if p < content_len && content[p] == b'\'' {
            return p + 1;
        }
    }
    i + 1
}

#[inline(always)]
pub fn handle_quoted_literal(
    content: &[u8],
    i: usize,
    quote: u8,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    *line_state |= STATE_CODE;
    let end_i = skip_literal(content, i + 1, quote);
    let nl = count_newlines_avx2(&content[i + 1..end_i]);
    if nl > 0 {
        acc.code_lines += nl as i64;
        acc.lines_processed += nl as i64;
    }
    end_i
}

#[inline(always)]
pub fn handle_triple_or_quoted_literal(
    content: &[u8],
    i: usize,
    quote: u8,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    *line_state |= STATE_CODE;
    let content_len = content.len();
    let end_i = if i + 2 < content_len && content[i + 1] == quote && content[i + 2] == quote {
        skip_triple_literal(content, i + 3, quote)
    } else {
        skip_literal(content, i + 1, quote)
    };
    let nl = count_newlines_avx2(&content[i + 1..end_i]);
    if nl > 0 {
        acc.code_lines += nl as i64;
        acc.lines_processed += nl as i64;
    }
    end_i
}

#[inline(always)]
pub fn handle_cpp_apostrophe(
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    if i > 0 && i + 1 < content.len() {
        let prev = content[i - 1];
        let next = content[i + 1];
        if IDENT_CONT[prev as usize] != 0 && IDENT_CONT[next as usize] != 0 {
            *line_state |= STATE_CODE;
            return i + 1;
        }
    }
    handle_quoted_literal(content, i, b'\'', line_state, acc)
}

#[inline(always)]
pub fn handle_raw_quoted_literal(
    content: &[u8],
    i: usize,
    quote: u8,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    *line_state |= STATE_CODE;
    let end_i = match find_byte_avx2(&content[i + 1..], quote) {
        Some(pos) => i + 1 + pos + 1,
        None => content.len(),
    };
    let nl = count_newlines_avx2(&content[i + 1..end_i]);
    if nl > 0 {
        acc.code_lines += nl as i64;
        acc.lines_processed += nl as i64;
    }
    end_i
}

#[inline(always)]
pub fn finish_trailing_line(
    content: &[u8],
    line_state: u8,
    acc: &mut ParseResult<'_>,
) {
    if content.last().is_none_or(|&b| b == b'\n') {
        return;
    }
    if (line_state & STATE_CODE) != 0 {
        acc.code_lines += 1;
    } else if (line_state & STATE_COMMENT) != 0 {
        acc.comment_lines += 1;
    } else {
        acc.blank_lines += 1;
    }
    acc.lines_processed += 1;
}

#[inline(always)]
fn is_blank_line_bytes(line: &[u8]) -> bool {
    line.iter().all(|&b| b == b' ' || b == b'\t' || b == b'\r')
}

#[inline(always)]
pub fn count_doc_tail_lines(
    content: &[u8],
    start: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    let content_len = content.len();
    let mut cur = start;
    while cur < content_len {
        let Some(pos) = find_byte_avx2(&content[cur..], b'\n') else {
            *line_state = if is_blank_line_bytes(&content[cur..]) {
                STATE_NONE
            } else {
                STATE_COMMENT
            };
            return content_len;
        };
        let nl_abs = cur + pos;
        if is_blank_line_bytes(&content[cur..nl_abs]) {
            acc.blank_lines += 1;
        } else {
            acc.comment_lines += 1;
        }
        acc.lines_processed += 1;
        cur = nl_abs + 1;
    }
    *line_state = STATE_NONE;
    content_len
}

#[inline(always)]
pub fn skip_line_delimited_doc_block(
    content: &[u8],
    start: usize,
    end_marker: &[u8],
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    let content_len = content.len();
    let marker_len = end_marker.len();
    let mut block_i = start;
    while block_i < content_len {
        let Some(pos) = find_byte_avx2(&content[block_i..], b'\n') else {
            *line_state = if is_blank_line_bytes(&content[block_i..]) {
                STATE_NONE
            } else {
                STATE_COMMENT
            };
            return content_len;
        };
        let nl_abs = block_i + pos;
        if is_blank_line_bytes(&content[block_i..nl_abs]) {
            acc.blank_lines += 1;
        } else {
            acc.comment_lines += 1;
        }
        acc.lines_processed += 1;
        block_i = nl_abs + 1;
        if block_i + marker_len <= content_len
            && &content[block_i..block_i + marker_len] == end_marker
        {
            let term = if block_i + marker_len < content_len {
                content[block_i + marker_len]
            } else {
                b'\n'
            };
            if term == b' ' || term == b'\t' || term == b'\r' || term == b'\n' {
                return finish_line_comment(content, block_i + marker_len, line_state, acc);
            }
        }
    }
    *line_state = STATE_NONE;
    content_len
}

#[inline(always)]
fn dispatch_special(
    spec: &Spec,
    kind: u8,
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    let content_len = content.len();
    match spec.actions[kind as usize] {
        SpecialAction::None => {
            *line_state |= STATE_CODE;
            i + 1
        }
        SpecialAction::LineComment => finish_line_comment(content, i + 1, line_state, acc),
        SpecialAction::LineCommentCur => finish_line_comment(content, i, line_state, acc),
        SpecialAction::DoubleByteLineComment(b1) => {
            if i + 1 < content_len && content[i + 1] == b1 {
                finish_line_comment(content, i + 2, line_state, acc)
            } else {
                *line_state |= STATE_CODE;
                i + 1
            }
        }
        SpecialAction::CSlash => handle_c_slash_comments(content, i, line_state, acc),
        SpecialAction::CBlockOnly => {
            if i + 1 < content_len && content[i + 1] == b'*' {
                handle_c_block_comment(content, i + 2, line_state, acc)
            } else {
                *line_state |= STATE_CODE;
                i + 1
            }
        }
        SpecialAction::SplicedCSlash => handle_spliced_c_slash_comments(content, i, line_state, acc),
        SpecialAction::NestedCSlash => handle_nested_c_slash_comments(content, i, line_state, acc),
        SpecialAction::NestedBlock2(open1, close0, close1) => {
            handle_nested_2byte_comment(content, i, [content[i], open1], [close0, close1], line_state, acc)
        }
        SpecialAction::Block2(open1, close0, close1) => {
            if i + 1 < content_len && content[i + 1] == open1 {
                let end_i = skip_non_nested_2byte_comment(content, i + 2, close0, close1);
                finish_block_comment(content, i + 2, end_i, line_state, acc)
            } else {
                *line_state |= STATE_CODE;
                i + 1
            }
        }
        SpecialAction::BlockUntilByte(close_byte) => {
            let end_i = match find_byte_avx2(&content[i + 1..], close_byte) {
                Some(pos) => i + 1 + pos + 1,
                None => content_len,
            };
            finish_block_comment(content, i + 1, end_i, line_state, acc)
        }
        SpecialAction::HtmlComment => {
            if i + 3 < content_len
                && content[i + 1] == b'!'
                && content[i + 2] == b'-'
                && content[i + 3] == b'-'
            {
                handle_html_comment(content, i + 4, line_state, acc)
            } else {
                *line_state |= STATE_CODE;
                i + 1
            }
        }
        SpecialAction::Quoted(q) => handle_quoted_literal(content, i, q, line_state, acc),
        SpecialAction::TripleOrQuoted(q) => {
            handle_triple_or_quoted_literal(content, i, q, line_state, acc)
        }
        SpecialAction::CharOrLifetime => handle_char_or_lifetime(content, i, line_state),
        SpecialAction::CppApostrophe => handle_cpp_apostrophe(content, i, line_state, acc),
        SpecialAction::RawQuoted(q) => handle_raw_quoted_literal(content, i, q, line_state, acc),
        SpecialAction::Custom => {
            if let Some(cs) = spec.custom_special {
                cs(kind, spec, content, i, line_state, acc)
            } else {
                *line_state |= STATE_CODE;
                i + 1
            }
        }
    }
}

pub fn parse_into(spec: &Spec, content: &[u8], acc: &mut ParseResult<'_>) {
    let content_len = content.len();
    if content_len == 0 {
        return;
    }

    let mut tmpl = TemplateStack::new();
    let mut line_state = STATE_NONE;
    let mut i = 0usize;
    while i < content_len {
        if line_state == STATE_NONE {
            while i < content_len
                && (content[i] == b' ' || content[i] == b'\t' || content[i] == b'\r')
            {
                i += 1;
            }
            if i >= content_len {
                break;
            }
            if content[i] == b'\n' {
                acc.blank_lines += 1;
                acc.lines_processed += 1;
                i += 1;
                continue;
            }
            if let Some(hl) = spec.handle_line_start {
                let next_i = hl(content, i, &mut line_state, acc);
                debug_assert!(next_i >= i && next_i <= content_len);
                if next_i != i {
                    i = next_i;
                    continue;
                }
            }
        }

        let in_interp = spec.supports_templates && !tmpl.is_empty();
        let kinds = if in_interp {
            &JS_TOKEN_KIND_INTERP
        } else {
            &spec.token_kind
        };

        if kinds[content[i] as usize] <= TOK_CODE && content[i] != b'\n' {
            line_state |= STATE_CODE;
            i += 1;
            if i < content_len
                && kinds[content[i] as usize] <= TOK_CODE
                && content[i] != b'\n'
            {
                let lut_lo = if in_interp {
                    &JS_TOKEN_INTERP_LUT_LO
                } else {
                    &spec.token_lut_lo
                };
                i = skip_non_tokens_with_lut_avx2(content, i, kinds, lut_lo);
            }
            if i >= content_len {
                break;
            }
        }

        let b = content[i];
        let kind = kinds[b as usize];
        match kind {
            TOK_NL => {
                if (line_state & STATE_CODE) != 0 {
                    acc.code_lines += 1;
                } else if (line_state & STATE_COMMENT) != 0 {
                    acc.comment_lines += 1;
                } else {
                    acc.blank_lines += 1;
                }
                acc.lines_processed += 1;
                line_state = STATE_NONE;
                i += 1;
            }
            TOK_IDENT => {
                line_state |= STATE_CODE;
                let start = i;
                let end = if spec.has_dollar_ident {
                    skip_js_ident_cont_avx2(content, i + 1)
                } else {
                    skip_ident_cont_avx2(content, i + 1)
                };
                if let Some(hi) = spec.handle_ident {
                    let (next_i, try_kw) = hi(spec, content, start, end, &mut line_state, acc);
                    debug_assert!(next_i >= end && next_i <= content_len);
                    if try_kw && let Some(idx) = match_keyword(spec, &content[start..end]) {
                        acc.keyword_counts[idx] += 1;
                        acc.total_keywords += 1;
                    }
                    i = next_i;
                } else {
                    i = end;
                    if let Some(idx) = match_keyword(spec, &content[start..end]) {
                        acc.keyword_counts[idx] += 1;
                        acc.total_keywords += 1;
                    }
                }
            }
            7 if spec.supports_templates => {
                line_state |= STATE_CODE;
                let end_i = skip_template(content, i + 1, &mut tmpl);
                let nl = count_newlines_avx2(&content[i + 1..end_i]);
                if nl > 0 {
                    acc.code_lines += nl as i64;
                    acc.lines_processed += nl as i64;
                }
                i = end_i;
            }
            8 if spec.supports_templates => {
                line_state |= STATE_CODE;
                tmpl.open_brace();
                i += 1;
            }
            9 if spec.supports_templates => {
                line_state |= STATE_CODE;
                if tmpl.close_brace() {
                    let end_i = skip_template(content, i + 1, &mut tmpl);
                    let nl = count_newlines_avx2(&content[i + 1..end_i]);
                    if nl > 0 {
                        acc.code_lines += nl as i64;
                        acc.lines_processed += nl as i64;
                    }
                    i = end_i;
                } else {
                    i += 1;
                }
            }
            _ => {
                let next_i = dispatch_special(spec, kind, content, i, &mut line_state, acc);
                debug_assert!(next_i > i && next_i <= content_len);
                i = next_i;
            }
        }
    }
    finish_trailing_line(content, line_state, acc);
}
