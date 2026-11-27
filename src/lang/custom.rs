use super::lexer::{
    count_doc_tail_lines, count_newlines_avx2, find_byte_avx2, finish_block_comment,
    finish_line_comment, handle_c_block_comment, handle_nested_c_slash_comments,
    handle_quoted_literal, handle_triple_or_quoted_literal, match_keyword,
    skip_ident_cont_avx2, skip_js_ident_cont_avx2, skip_line_delimited_doc_block,
    skip_lisp_datum, skip_lisp_datum_with, skip_nested_2byte_comment,
    skip_nested_hash_bracket_comment, skip_nested_hash_equal_comment,
    skip_nested_plus_slash_comment, skip_triple_literal, ParseResult, Spec, IDENT_CONT,
    STATE_CODE, STATE_NONE,
};

pub fn is_d_dep_file(probe: &[u8]) -> bool {
    let mut i = 0;
    while i < probe.len() && probe[i] != b'\n' {
        i += 1;
    }
    let first_line = &probe[..i];
    let mut has_colon_space = false;
    let mut j = 0;
    while j + 1 < first_line.len() {
        if first_line[j] == b':' && (first_line[j + 1] == b' ' || first_line[j + 1] == b'\t') {
            has_colon_space = true;
            break;
        }
        j += 1;
    }
    if !has_colon_space {
        return false;
    }
    let target_part = &first_line[..j];
    !target_part.is_empty() && !target_part.contains(&b' ') && !target_part.contains(&b'\t')
}

#[inline(always)]
fn contains_token_word(haystack: &[u8], token: &[u8]) -> bool {
    let mut i = 0;
    while i + token.len() <= haystack.len() {
        if &haystack[i..i + token.len()] == token {
            let next_ok = i + token.len() == haystack.len()
                || !(haystack[i + token.len()].is_ascii_alphanumeric()
                    || haystack[i + token.len()] == b'_');
            if next_ok {
                return true;
            }
        }
        i += 1;
    }
    false
}

#[inline(always)]
fn scan_ident(bytes: &[u8], start: usize) -> usize {
    let mut end = start;
    while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
        end += 1;
    }
    end
}

#[inline(always)]
fn is_c_brace_control_line(trimmed: &[u8]) -> bool {
    if trimmed.ends_with(b"{") {
        let mut k = trimmed.len() - 1;
        while k > 0 && (trimmed[k - 1] == b' ' || trimmed[k - 1] == b'\t') {
            k -= 1;
        }
        if k > 0 && trimmed[k - 1] == b')' {
            return true;
        }
        for kw in [b"else".as_slice(), b"do".as_slice()] {
            if trimmed.starts_with(kw) && k == kw.len() {
                return true;
            }
        }
    }
    if trimmed.starts_with(b"}") {
        let mut k = 1;
        while k < trimmed.len() && (trimmed[k] == b' ' || trimmed[k] == b'\t') {
            k += 1;
        }
        let after = &trimmed[k..];
        if after.starts_with(b"else")
            && (after.len() == 4 || matches!(after[4], b' ' | b'\t' | b'{'))
        {
            return true;
        }
    }
    false
}

pub fn is_objc_file(content: &[u8]) -> bool {
    let mut matlab_block_depth = 0usize;
    for raw_line in content.split(|&b| b == b'\n') {
        let mut line = raw_line;
        if line.ends_with(b"\r") {
            line = &line[..line.len() - 1];
        }
        let mut s = 0;
        while s < line.len() && (line[s] == b' ' || line[s] == b'\t') {
            s += 1;
        }
        let mut e = line.len();
        while e > s && (line[e - 1] == b' ' || line[e - 1] == b'\t') {
            e -= 1;
        }
        let trimmed = &line[s..e];
        if trimmed == b"%{" {
            matlab_block_depth += 1;
            continue;
        }
        if matlab_block_depth > 0 {
            if trimmed == b"%}" {
                matlab_block_depth -= 1;
            }
            continue;
        }
        if trimmed.is_empty() || trimmed[0] == b'%' {
            continue;
        }
        if is_c_brace_control_line(trimmed)
            || trimmed.starts_with(b"//")
            || trimmed.starts_with(b"/*")
            || trimmed.starts_with(b"- (")
            || trimmed.starts_with(b"+ (")
            || trimmed.starts_with(b"-(")
            || trimmed.starts_with(b"+(")
        {
            return true;
        }
        if trimmed[0] == b'#' {
            let mut p = 1;
            while p < trimmed.len() && (trimmed[p] == b' ' || trimmed[p] == b'\t') {
                p += 1;
            }
            let end = scan_ident(trimmed, p);
            if matches!(
                &trimmed[p..end],
                b"import"
                    | b"include"
                    | b"define"
                    | b"undef"
                    | b"ifdef"
                    | b"ifndef"
                    | b"if"
                    | b"elif"
                    | b"else"
                    | b"endif"
                    | b"pragma"
                    | b"error"
                    | b"warning"
                    | b"line"
            ) {
                return true;
            }
        }
        if trimmed[0] == b'@' {
            let end = scan_ident(trimmed, 1);
            if matches!(
                &trimmed[1..end],
                b"interface"
                    | b"implementation"
                    | b"protocol"
                    | b"end"
                    | b"class"
                    | b"property"
                    | b"synthesize"
                    | b"dynamic"
                    | b"autoreleasepool"
                    | b"synchronized"
                    | b"try"
                    | b"catch"
                    | b"finally"
                    | b"throw"
                    | b"selector"
                    | b"encode"
                    | b"compatibility_alias"
                    | b"defs"
                    | b"optional"
                    | b"required"
                    | b"public"
                    | b"package"
                    | b"protected"
                    | b"private"
                    | b"return"
                    | b"YES"
                    | b"NO"
                    | b"yes"
                    | b"no"
                    | b"true"
                    | b"false"
            ) {
                return true;
            }
        }
        if trimmed[0].is_ascii_alphabetic() || trimmed[0] == b'_' {
            let end = scan_ident(trimmed, 0);
            if end < trimmed.len()
                && matches!(trimmed[end], b' ' | b'\t' | b'*')
                && matches!(
                    &trimmed[..end],
                    b"void"
                        | b"int"
                        | b"char"
                        | b"short"
                        | b"long"
                        | b"float"
                        | b"double"
                        | b"typedef"
                        | b"static"
                        | b"extern"
                        | b"struct"
                        | b"union"
                        | b"enum"
                        | b"unsigned"
                        | b"signed"
                        | b"const"
                        | b"volatile"
                        | b"register"
                        | b"auto"
                        | b"goto"
                        | b"bool"
                        | b"BOOL"
                        | b"size_t"
                        | b"ssize_t"
                        | b"ptrdiff_t"
                        | b"intptr_t"
                        | b"uintptr_t"
                        | b"int8_t"
                        | b"int16_t"
                        | b"int32_t"
                        | b"int64_t"
                        | b"uint8_t"
                        | b"uint16_t"
                        | b"uint32_t"
                        | b"uint64_t"
                        | b"id"
                        | b"Class"
                        | b"SEL"
                        | b"IMP"
                        | b"instancetype"
                        | b"NSInteger"
                        | b"NSUInteger"
                        | b"CGFloat"
                )
            {
                let mut q = end;
                while q < trimmed.len() && (trimmed[q] == b' ' || trimmed[q] == b'\t') {
                    q += 1;
                }
                if q < trimmed.len()
                    && (trimmed[q].is_ascii_alphabetic()
                        || matches!(trimmed[q], b'_' | b'*' | b'(' | b'{'))
                {
                    return true;
                }
            }
        }
        if trimmed.windows(2).any(|w| w == b"@\"")
            || trimmed
                .windows(10)
                .any(|w| w == b"@selector(" || w == b"@protocol(")
            || trimmed.windows(8).any(|w| w == b"@encode(")
            || contains_token_word(trimmed, b"@YES")
            || contains_token_word(trimmed, b"@NO")
        {
            return true;
        }
    }
    false
}

#[inline(always)]
pub fn skip_rust_raw_string(content: &[u8], start_i: usize, hashes: usize) -> usize {
    let content_len = content.len();
    let mut i = start_i;
    while i < content_len {
        let Some(pos) = find_byte_avx2(&content[i..], b'"') else {
            return content_len;
        };
        let quote_idx = i + pos;
        let after_quote = quote_idx + 1;
        if after_quote + hashes > content_len {
            return content_len;
        }
        let mut matched = true;
        for k in 0..hashes {
            if content[after_quote + k] != b'#' {
                matched = false;
                break;
            }
        }
        if matched {
            return after_quote + hashes;
        }
        i = after_quote;
    }
    content_len
}

pub fn handle_rust_ident(
    _spec: &Spec,
    content: &[u8],
    start: usize,
    end: usize,
    _line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> (usize, bool) {
    let content_len = content.len();
    let cand = &content[start..end];
    if end < content_len {
        let next_b = content[end];
        if next_b == b'#' && (cand == b"r" || cand == b"br" || cand == b"cr") {
            let mut hash_end = end + 1;
            while hash_end < content_len && content[hash_end] == b'#' {
                hash_end += 1;
            }
            let hashes = hash_end - end;
            if hashes == 1
                && cand == b"r"
                && hash_end < content_len
                && IDENT_CONT[content[hash_end] as usize] != 0
            {
                return (skip_ident_cont_avx2(content, hash_end + 1), false);
            }
            if hash_end < content_len && content[hash_end] == b'"' {
                let next_i = skip_rust_raw_string(content, hash_end + 1, hashes);
                let nl = count_newlines_avx2(&content[hash_end + 1..next_i]);
                if nl > 0 {
                    acc.code_lines += nl as i64;
                    acc.lines_processed += nl as i64;
                }
                return (next_i, false);
            }
        } else if next_b == b'"' && (cand == b"r" || cand == b"br" || cand == b"cr") {
            let next_i = skip_rust_raw_string(content, end + 1, 0);
            let nl = count_newlines_avx2(&content[end + 1..next_i]);
            if nl > 0 {
                acc.code_lines += nl as i64;
                acc.lines_processed += nl as i64;
            }
            return (next_i, false);
        }
    }
    (end, true)
}

pub fn handle_kdl_ident(
    _spec: &Spec,
    content: &[u8],
    start: usize,
    end: usize,
    _line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> (usize, bool) {
    let content_len = content.len();
    let cand = &content[start..end];
    if end < content_len {
        let next_b = content[end];
        if next_b == b'#' && cand == b"r" {
            let mut hash_end = end + 1;
            while hash_end < content_len && content[hash_end] == b'#' {
                hash_end += 1;
            }
            let hashes = hash_end - end;
            if hashes == 1
                && hash_end < content_len
                && IDENT_CONT[content[hash_end] as usize] != 0
            {
                return (skip_ident_cont_avx2(content, hash_end + 1), false);
            }
            if hash_end < content_len && content[hash_end] == b'"' {
                let next_i = skip_rust_raw_string(content, hash_end + 1, hashes);
                let nl = count_newlines_avx2(&content[hash_end + 1..next_i]);
                if nl > 0 {
                    acc.code_lines += nl as i64;
                    acc.lines_processed += nl as i64;
                }
                return (next_i, false);
            }
        } else if next_b == b'"' && cand == b"r" {
            let next_i = skip_rust_raw_string(content, end + 1, 0);
            let nl = count_newlines_avx2(&content[end + 1..next_i]);
            if nl > 0 {
                acc.code_lines += nl as i64;
                acc.lines_processed += nl as i64;
            }
            return (next_i, false);
        }
    }
    (end, true)
}

pub fn handle_bash_ident(
    _spec: &Spec,
    content: &[u8],
    start: usize,
    end: usize,
    _line_state: &mut u8,
    _acc: &mut ParseResult<'_>,
) -> (usize, bool) {
    let is_var = start > 0 && content[start - 1] == b'$';
    (end, !is_var)
}

pub fn handle_at_prefix_ident(
    spec: &Spec,
    content: &[u8],
    start: usize,
    end: usize,
    _line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> (usize, bool) {
    if start < end && content[start] == b'@' {
        if start + 1 < end
            && let Some(idx) = match_keyword(spec, &content[start + 1..end])
        {
            acc.keyword_counts[idx] += 1;
            acc.total_keywords += 1;
        }
        return (end, false);
    }
    (end, true)
}

pub fn handle_tex_ident(
    spec: &Spec,
    content: &[u8],
    start: usize,
    end: usize,
    _line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> (usize, bool) {
    if start < end && content[start] == b'\\' {
        if start + 1 < end
            && let Some(idx) = match_keyword(spec, &content[start + 1..end])
        {
            acc.keyword_counts[idx] += 1;
            acc.total_keywords += 1;
        }
        return (end, false);
    }
    (end, true)
}

pub fn handle_php_ident(
    _spec: &Spec,
    content: &[u8],
    start: usize,
    end: usize,
    _line_state: &mut u8,
    _acc: &mut ParseResult<'_>,
) -> (usize, bool) {
    let is_var_or_prop = if start > 0 {
        let p1 = content[start - 1];
        p1 == b'$' || (start >= 2 && content[start - 2] == b'-' && p1 == b'>')
    } else {
        false
    };
    (end, !is_var_or_prop)
}

pub fn handle_j_lang_ident(
    _spec: &Spec,
    content: &[u8],
    start: usize,
    end: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> (usize, bool) {
    if &content[start..end] == b"NB" && end < content.len() && content[end] == b'.' {
        let mut p = start;
        let mut has_prev_code = false;
        while p > 0 {
            p -= 1;
            let b = content[p];
            if b == b'\n' {
                break;
            }
            if b != b' ' && b != b'\t' && b != b'\r' {
                has_prev_code = true;
                break;
            }
        }
        if !has_prev_code {
            *line_state &= !STATE_CODE;
        }
        return (finish_line_comment(content, end + 1, line_state, acc), false);
    }
    (end, true)
}

pub fn handle_perl_line_start(
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    let content_len = content.len();
    if (i == 0 || content[i - 1] == b'\n')
        && content[i] == b'='
        && i + 1 < content_len
        && ((content[i + 1] >= b'a' && content[i + 1] <= b'z')
            || (content[i + 1] >= b'A' && content[i + 1] <= b'Z'))
    {
        if i + 4 <= content_len
            && &content[i..i + 4] == b"=cut"
            && (i + 4 == content_len
                || matches!(content[i + 4], b' ' | b'\t' | b'\r' | b'\n'))
        {
            return finish_line_comment(content, i + 4, line_state, acc);
        }
        return skip_line_delimited_doc_block(content, i, b"=cut", line_state, acc);
    }
    i
}

pub fn handle_perl_ident(
    _spec: &Spec,
    content: &[u8],
    start: usize,
    end: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> (usize, bool) {
    let content_len = content.len();
    let cand = &content[start..end];
    if (start == 0 || content[start - 1] == b'\n')
        && (cand == b"__DATA__" || cand == b"__END__")
    {
        let mut p = end;
        while p < content_len
            && (content[p] == b' ' || content[p] == b'\t' || content[p] == b'\r')
        {
            p += 1;
        }
        if p == content_len {
            *line_state |= STATE_CODE;
            return (content_len, false);
        }
        if content[p] == b'\n' {
            acc.code_lines += 1;
            acc.lines_processed += 1;
            return (count_doc_tail_lines(content, p + 1, line_state, acc), false);
        }
    }

    let is_sigil_or_method = if start > 0 {
        let p1 = content[start - 1];
        p1 == b'$'
            || p1 == b'@'
            || p1 == b'%'
            || (start >= 2 && content[start - 2] == b'-' && p1 == b'>')
    } else {
        false
    };
    (end, !is_sigil_or_method)
}

pub fn handle_perl_special(
    _kind: u8,
    _spec: &Spec,
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    if i > 0 && content[i - 1] == b'$' && (i < 2 || content[i - 2] != b'$') {
        *line_state |= STATE_CODE;
        return skip_ident_cont_avx2(content, i + 1);
    }
    finish_line_comment(content, i + 1, line_state, acc)
}

pub fn handle_ruby_line_start(
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    let content_len = content.len();
    if (i == 0 || content[i - 1] == b'\n')
        && i + 5 < content_len
        && &content[i..i + 6] == b"=begin"
    {
        let next_byte = if i + 6 < content_len {
            content[i + 6]
        } else {
            b'\n'
        };
        if next_byte == b' ' || next_byte == b'\t' || next_byte == b'\r' || next_byte == b'\n' {
            return skip_line_delimited_doc_block(content, i, b"=end", line_state, acc);
        }
    }
    i
}

pub fn handle_ruby_ident(
    _spec: &Spec,
    content: &[u8],
    start: usize,
    end: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> (usize, bool) {
    let content_len = content.len();
    let cand = &content[start..end];
    if (start == 0 || content[start - 1] == b'\n') && cand == b"__END__" {
        let mut p = end;
        while p < content_len
            && (content[p] == b' ' || content[p] == b'\t' || content[p] == b'\r')
        {
            p += 1;
        }
        if p == content_len {
            *line_state |= STATE_CODE;
            return (content_len, false);
        }
        if content[p] == b'\n' {
            acc.code_lines += 1;
            acc.lines_processed += 1;
            return (count_doc_tail_lines(content, p + 1, line_state, acc), false);
        }
    }

    let is_method_or_symbol = if start > 0 {
        let p1 = content[start - 1];
        p1 == b':' || (start >= 2 && content[start - 2] == b'.' && p1 != b'.') || p1 == b'.'
    } else {
        false
    };

    if is_method_or_symbol {
        return (end, false);
    }

    if end < content_len && content[end] == b'?' {
        if cand == b"defined" {
            return (end + 1, true);
        }
        return (end + 1, false);
    }
    if end < content_len && content[end] == b'!' {
        return (end + 1, false);
    }
    (end, true)
}

pub fn handle_star_line_start(
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    if i < content.len() && content[i] == b'*' {
        return finish_line_comment(content, i + 1, line_state, acc);
    }
    i
}

pub fn handle_batch_line_start(
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    let content_len = content.len();
    if i + 1 < content_len && content[i] == b':' && content[i + 1] == b':' {
        return finish_line_comment(content, i + 2, line_state, acc);
    }
    if i + 3 <= content_len
        && (content[i] == b'r' || content[i] == b'R')
        && (content[i + 1] == b'e' || content[i + 1] == b'E')
        && (content[i + 2] == b'm' || content[i + 2] == b'M')
        && (i + 3 == content_len
            || content[i + 3] == b' '
            || content[i + 3] == b'\t'
            || content[i + 3] == b'\r'
            || content[i + 3] == b'\n'
            || content[i + 3] == b'/'
            || content[i + 3] == b'\\'
            || content[i + 3] == b'.')
    {
        return finish_line_comment(content, i + 3, line_state, acc);
    }
    i
}

pub fn handle_batch_ident(
    spec: &Spec,
    content: &[u8],
    start: usize,
    end: usize,
    _line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> (usize, bool) {
    if start < end && (content[start] == b'@' || content[start] == b'%') {
        if let Some(idx) = match_keyword(spec, &content[start + 1..end]) {
            acc.keyword_counts[idx] += 1;
            acc.total_keywords += 1;
        }
        return (end, false);
    }
    (end, true)
}

pub fn handle_cobol_line_start(
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    let mut line_start = i;
    let min_start = i.saturating_sub(6);
    while line_start > min_start && content[line_start - 1] != b'\n' {
        line_start -= 1;
    }
    if (line_start == 0 || content[line_start - 1] == b'\n') && line_start + 6 < content.len() {
        let ind = content[line_start + 6];
        if (ind == b'*' || ind == b'/')
            && content[line_start..line_start + 6]
                .iter()
                .all(|&b| b == b' ' || b.is_ascii_digit())
        {
            return finish_line_comment(content, line_start + 7, line_state, acc);
        }
    }
    i
}

pub fn handle_cobol_special(
    _kind: u8,
    _spec: &Spec,
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    if i + 1 < content.len() && content[i + 1] == b'>' {
        finish_line_comment(content, i + 1, line_state, acc)
    } else {
        *line_state |= STATE_CODE;
        i + 1
    }
}

pub fn handle_fortran_line_start(
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    if i > 0 && content[i - 1] != b'\n' {
        return i;
    }
    let b = content[i];
    if b == b'*' {
        return finish_line_comment(content, i + 1, line_state, acc);
    }
    if b == b'c' || b == b'C' {
        let content_len = content.len();
        if i + 1 < content_len {
            let next = content[i + 1];
            if next.is_ascii_alphanumeric()
                || next == b'_'
                || next == b'('
                || next == b'%'
                || next == b'['
            {
                return i;
            }
            let mut k = i + 1;
            while k < content_len && (content[k] == b' ' || content[k] == b'\t') {
                k += 1;
            }
            if k < content_len
                && content[k] == b'='
                && (k + 1 >= content_len || content[k + 1] != b'=')
            {
                return i;
            }
        }
        return finish_line_comment(content, i + 1, line_state, acc);
    }
    i
}

pub fn handle_assembly_special(
    _kind: u8,
    _spec: &Spec,
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    if *line_state == STATE_NONE {
        let mut p = i + 1;
        while p < content.len() && (content[p] == b' ' || content[p] == b'\t') {
            p += 1;
        }
        let mut end = p;
        while end < content.len() && (content[end].is_ascii_alphanumeric() || content[end] == b'_') {
            end += 1;
        }
        let dir = &content[p..end];
        let is_cpp = if p == i + 1 {
            matches!(
                dir,
                b"include"
                    | b"define"
                    | b"undef"
                    | b"ifdef"
                    | b"ifndef"
                    | b"if"
                    | b"elif"
                    | b"else"
                    | b"endif"
                    | b"pragma"
                    | b"error"
                    | b"warning"
                    | b"line"
            )
        } else if dir == b"include" {
            let mut q = end;
            while q < content.len() && (content[q] == b' ' || content[q] == b'\t') {
                q += 1;
            }
            q < content.len() && (content[q] == b'<' || content[q] == b'"')
        } else {
            matches!(
                dir,
                b"define" | b"undef" | b"ifdef" | b"ifndef" | b"elif" | b"endif" | b"pragma"
            )
        };
        if is_cpp {
            *line_state |= STATE_CODE;
            return i + 1;
        }
    }
    finish_line_comment(content, i + 1, line_state, acc)
}

pub fn handle_clojure_special(
    _kind: u8,
    _spec: &Spec,
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    if i + 1 < content.len() && content[i + 1] == b'_' {
        let end_i = skip_lisp_datum_with(content, i + 2, b'_');
        return finish_block_comment(content, i + 2, end_i, line_state, acc);
    }
    *line_state |= STATE_CODE;
    i + 1
}

#[inline(always)]
fn find_triple_hash(slice: &[u8]) -> Option<usize> {
    let mut cur = 0;
    while let Some(pos) = find_byte_avx2(&slice[cur..], b'#') {
        let idx = cur + pos;
        if idx + 2 < slice.len() && slice[idx + 1] == b'#' && slice[idx + 2] == b'#' {
            return Some(idx);
        }
        cur = idx + 1;
    }
    None
}

pub fn handle_coffeescript_special(
    _kind: u8,
    _spec: &Spec,
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    let content_len = content.len();
    if i + 2 < content_len && content[i + 1] == b'#' && content[i + 2] == b'#' {
        let body_start = i + 3;
        let end_i = match find_triple_hash(&content[body_start..]) {
            Some(pos) => body_start + pos + 3,
            None => content_len,
        };
        return finish_block_comment(content, body_start, end_i, line_state, acc);
    }
    finish_line_comment(content, i + 1, line_state, acc)
}

#[inline(always)]
fn has_raw_string_prefix(content: &[u8], quote_idx: usize) -> bool {
    if quote_idx == 0 || content[quote_idx - 1] != b'R' {
        return false;
    }
    let r_idx = quote_idx - 1;
    if r_idx == 0 || IDENT_CONT[content[r_idx - 1] as usize] == 0 {
        return true;
    }
    let p1 = content[r_idx - 1];
    if (p1 == b'L' || p1 == b'u' || p1 == b'U')
        && (r_idx == 1 || IDENT_CONT[content[r_idx - 2] as usize] == 0)
    {
        return true;
    }
    if p1 == b'8'
        && r_idx >= 2
        && content[r_idx - 2] == b'u'
        && (r_idx == 2 || IDENT_CONT[content[r_idx - 3] as usize] == 0)
    {
        return true;
    }
    false
}

#[inline(always)]
fn try_skip_raw_string(content: &[u8], quote_idx: usize) -> Option<usize> {
    let content_len = content.len();
    let delim_start = quote_idx + 1;
    let max_scan = (delim_start + 17).min(content_len);
    let mut paren_idx = None;
    for (k, &b) in content[..max_scan].iter().enumerate().skip(delim_start) {
        if b == b'(' {
            paren_idx = Some(k);
            break;
        }
        if b == b')' || b == b'\\' || b == b'"' || b <= b' ' {
            return None;
        }
    }
    let open_paren = paren_idx?;
    let delim = &content[delim_start..open_paren];
    let delim_len = delim.len();
    let mut i = open_paren + 1;
    while i < content_len {
        let Some(pos) = find_byte_avx2(&content[i..], b')') else {
            return Some(content_len);
        };
        let close_paren = i + pos;
        let after_paren = close_paren + 1;
        if after_paren + delim_len < content_len
            && content[after_paren + delim_len] == b'"'
            && &content[after_paren..after_paren + delim_len] == delim
        {
            return Some(after_paren + delim_len + 1);
        }
        i = close_paren + 1;
    }
    Some(content_len)
}

pub fn handle_cpp_special(
    _kind: u8,
    _spec: &Spec,
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    *line_state |= STATE_CODE;
    if has_raw_string_prefix(content, i)
        && let Some(next_i) = try_skip_raw_string(content, i)
    {
        let nl = count_newlines_avx2(&content[i + 1..next_i]);
        if nl > 0 {
            acc.code_lines += nl as i64;
            acc.lines_processed += nl as i64;
        }
        return next_i;
    }
    handle_quoted_literal(content, i, b'"', line_state, acc)
}

#[inline(always)]
fn skip_csharp_verbatim(content: &[u8], start: usize, line_state: &mut u8, acc: &mut ParseResult<'_>) -> usize {
    *line_state |= STATE_CODE;
    let content_len = content.len();
    let mut j = start;
    while j < content_len {
        let Some(pos) = find_byte_avx2(&content[j..], b'"') else {
            j = content_len;
            break;
        };
        let q = j + pos;
        if q + 1 < content_len && content[q + 1] == b'"' {
            j = q + 2;
        } else {
            j = q + 1;
            break;
        }
    }
    let nl = count_newlines_avx2(&content[start..j]);
    if nl > 0 {
        acc.code_lines += nl as i64;
        acc.lines_processed += nl as i64;
    }
    j
}

pub fn handle_csharp_special(
    _kind: u8,
    _spec: &Spec,
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    let content_len = content.len();
    *line_state |= STATE_CODE;
    if content[i] == b'@' {
        if i + 1 < content_len && content[i + 1] == b'"' {
            return skip_csharp_verbatim(content, i + 2, line_state, acc);
        }
        return i + 1;
    }
    if i + 1 < content_len && content[i + 1] == b'@' && i + 2 < content_len && content[i + 2] == b'"' {
        return skip_csharp_verbatim(content, i + 3, line_state, acc);
    }
    if i + 1 < content_len && content[i + 1] == b'"' {
        return handle_quoted_literal(content, i + 1, b'"', line_state, acc);
    }
    i + 1
}

pub fn handle_d_special(
    _kind: u8,
    _spec: &Spec,
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    if i + 1 < content.len() && content[i + 1] == b'+' {
        let end_i = skip_nested_plus_slash_comment(content, i + 2);
        return finish_block_comment(content, i + 2, end_i, line_state, acc);
    }
    handle_nested_c_slash_comments(content, i, line_state, acc)
}

pub fn handle_dart_special(
    _kind: u8,
    spec: &Spec,
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    let content_len = content.len();
    if i + 1 < content_len && (content[i + 1] == b'"' || content[i + 1] == b'\'') {
        *line_state |= STATE_CODE;
        let quote = content[i + 1];
        if i + 3 < content_len && content[i + 2] == quote && content[i + 3] == quote {
            let end_i = skip_triple_literal(content, i + 4, quote);
            let nl = count_newlines_avx2(&content[i + 4..end_i]);
            if nl > 0 {
                acc.code_lines += nl as i64;
                acc.lines_processed += nl as i64;
            }
            end_i
        } else {
            let mut cur = i + 2;
            while cur < content_len && content[cur] != quote && content[cur] != b'\n' {
                cur += 1;
            }
            if cur < content_len && content[cur] == quote {
                cur + 1
            } else {
                cur
            }
        }
    } else {
        *line_state |= STATE_CODE;
        let end = skip_js_ident_cont_avx2(content, i + 1);
        if let Some(idx) = match_keyword(spec, &content[i..end]) {
            acc.keyword_counts[idx] += 1;
            acc.total_keywords += 1;
        }
        end
    }
}

pub fn handle_julia_special(
    _kind: u8,
    _spec: &Spec,
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    if i + 1 < content.len() && content[i + 1] == b'=' {
        let end_i = skip_nested_hash_equal_comment(content, i + 2);
        finish_block_comment(content, i + 2, end_i, line_state, acc)
    } else {
        finish_line_comment(content, i + 1, line_state, acc)
    }
}

#[inline(always)]
fn skip_lua_long_bracket(content: &[u8], start_bracket: usize) -> Option<usize> {
    let content_len = content.len();
    let mut eq_count = 0;
    let mut p = start_bracket + 1;
    while p < content_len && content[p] == b'=' {
        eq_count += 1;
        p += 1;
    }
    if p < content_len && content[p] == b'[' {
        let mut cur = p + 1;
        while cur < content_len {
            let Some(pos) = find_byte_avx2(&content[cur..], b']') else {
                return Some(content_len);
            };
            let close_start = cur + pos;
            let mut k = close_start + 1;
            let mut matched = 0;
            while matched < eq_count && k < content_len && content[k] == b'=' {
                matched += 1;
                k += 1;
            }
            if matched == eq_count && k < content_len && content[k] == b']' {
                return Some(k + 1);
            }
            cur = close_start + 1;
        }
        return Some(content_len);
    }
    None
}

pub fn handle_lua_special(
    _kind: u8,
    _spec: &Spec,
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    let content_len = content.len();
    if content[i] == b'-' {
        if i + 1 < content_len && content[i + 1] == b'-' {
            if i + 2 < content_len
                && content[i + 2] == b'['
                && let Some(end_i) = skip_lua_long_bracket(content, i + 2)
            {
                return finish_block_comment(content, i + 2, end_i, line_state, acc);
            }
            return finish_line_comment(content, i + 2, line_state, acc);
        }
        *line_state |= STATE_CODE;
        return i + 1;
    }
    *line_state |= STATE_CODE;
    if let Some(end_i) = skip_lua_long_bracket(content, i) {
        let nl = count_newlines_avx2(&content[i..end_i]);
        if nl > 0 {
            acc.code_lines += nl as i64;
            acc.lines_processed += nl as i64;
        }
        return end_i;
    }
    i + 1
}

pub fn handle_matlab_special(
    _kind: u8,
    _spec: &Spec,
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    if content[i] == b'%' {
        if i + 1 < content.len() && content[i + 1] == b'{' {
            let end_i = skip_nested_2byte_comment(content, i + 2, b'%', b'{', b'%', b'}');
            return finish_block_comment(content, i + 2, end_i, line_state, acc);
        }
        return finish_line_comment(content, i + 1, line_state, acc);
    }
    if i > 0 {
        let prev = content[i - 1];
        if IDENT_CONT[prev as usize] != 0
            || prev == b')'
            || prev == b']'
            || prev == b'}'
            || prev == b'.'
        {
            *line_state |= STATE_CODE;
            return i + 1;
        }
    }
    handle_quoted_literal(content, i, b'\'', line_state, acc)
}

pub fn handle_nim_special(
    _kind: u8,
    _spec: &Spec,
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    if i + 1 < content.len() && content[i + 1] == b'[' {
        let end_i = skip_nested_hash_bracket_comment(content, i + 2);
        return finish_block_comment(content, i + 2, end_i, line_state, acc);
    }
    finish_line_comment(content, i + 1, line_state, acc)
}

pub fn handle_nix_special(
    _kind: u8,
    _spec: &Spec,
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    let content_len = content.len();
    *line_state |= STATE_CODE;
    if i + 1 < content_len && content[i + 1] == b'\'' {
        let mut curr = i + 2;
        let mut closed = false;
        while curr + 1 < content_len {
            if content[curr] == b'\'' && content[curr + 1] == b'\'' {
                curr += 2;
                closed = true;
                break;
            }
            curr += 1;
        }
        if !closed {
            curr = content_len;
        }
        let nl = count_newlines_avx2(&content[i + 2..curr]);
        if nl > 0 {
            acc.code_lines += nl as i64;
            acc.lines_processed += nl as i64;
        }
        curr
    } else {
        i + 1
    }
}

pub fn handle_ocaml_special(
    _kind: u8,
    _spec: &Spec,
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    let content_len = content.len();
    if i + 1 < content_len
        && (content[i + 1] == b'|'
            || content[i + 1].is_ascii_lowercase()
            || content[i + 1] == b'_')
    {
        let mut bar = i + 1;
        while bar < content_len
            && (content[bar].is_ascii_lowercase() || content[bar] == b'_')
            && bar - i < 32
        {
            bar += 1;
        }
        if bar < content_len && content[bar] == b'|' {
            *line_state |= STATE_CODE;
            let delim = &content[i + 1..bar];
            let mut cur = bar + 1;
            let mut end_i = content_len;
            while cur < content_len {
                if content[cur] == b'|'
                    && cur + 1 + delim.len() < content_len
                    && &content[cur + 1..cur + 1 + delim.len()] == delim
                    && content[cur + 1 + delim.len()] == b'}'
                {
                    end_i = cur + 2 + delim.len();
                    break;
                }
                cur += 1;
            }
            let nl = count_newlines_avx2(&content[bar + 1..end_i]);
            if nl > 0 {
                acc.code_lines += nl as i64;
                acc.lines_processed += nl as i64;
            }
            return end_i;
        }
    }
    *line_state |= STATE_CODE;
    i + 1
}

pub fn handle_postscript_special(
    _kind: u8,
    _spec: &Spec,
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    *line_state |= STATE_CODE;
    let content_len = content.len();
    let mut depth = 1usize;
    let mut p = i + 1;
    while p < content_len {
        let b = content[p];
        if b == b'\\' {
            p += 2;
        } else if b == b'(' {
            depth += 1;
            p += 1;
        } else if b == b')' {
            depth -= 1;
            p += 1;
            if depth == 0 {
                let nl = count_newlines_avx2(&content[i + 1..p]);
                if nl > 0 {
                    acc.code_lines += nl as i64;
                    acc.lines_processed += nl as i64;
                }
                return p;
            }
        } else {
            p += 1;
        }
    }
    let nl = count_newlines_avx2(&content[i + 1..content_len]);
    if nl > 0 {
        acc.code_lines += nl as i64;
        acc.lines_processed += nl as i64;
    }
    content_len
}

pub fn handle_racket_scheme_special(
    _kind: u8,
    _spec: &Spec,
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    let content_len = content.len();
    if i + 1 < content_len && content[i + 1] == b'|' {
        let end_i = skip_nested_2byte_comment(content, i + 2, b'#', b'|', b'|', b'#');
        finish_block_comment(content, i + 2, end_i, line_state, acc)
    } else if i + 1 < content_len && content[i + 1] == b';' {
        let end_i = skip_lisp_datum(content, i + 2);
        finish_block_comment(content, i + 2, end_i, line_state, acc)
    } else {
        *line_state |= STATE_CODE;
        i + 1
    }
}

pub fn handle_scala_special(
    _kind: u8,
    spec: &Spec,
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    if i + 1 < content.len() && content[i + 1] == b'"' {
        handle_triple_or_quoted_literal(content, i + 1, b'"', line_state, acc)
    } else {
        *line_state |= STATE_CODE;
        let end = skip_js_ident_cont_avx2(content, i + 1);
        if let Some(idx) = match_keyword(spec, &content[i..end]) {
            acc.keyword_counts[idx] += 1;
            acc.total_keywords += 1;
        }
        end
    }
}

pub fn handle_sql_special(
    _kind: u8,
    _spec: &Spec,
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    if content[i] == b'/' {
        if i + 1 < content.len() && content[i + 1] == b'*' {
            return handle_c_block_comment(content, i + 2, line_state, acc);
        }
        *line_state |= STATE_CODE;
        return i + 1;
    }
    let content_len = content.len();
    *line_state |= STATE_CODE;
    let mut cur = i + 1;
    while cur < content_len {
        if content[cur] == b'\'' {
            if cur + 1 < content_len && content[cur + 1] == b'\'' {
                cur += 2;
                continue;
            }
            cur += 1;
            break;
        }
        if content[cur] == b'\\' && cur + 1 < content_len {
            cur += 2;
            continue;
        }
        cur += 1;
    }
    let nl = count_newlines_avx2(&content[i + 1..cur]);
    if nl > 0 {
        acc.code_lines += nl as i64;
        acc.lines_processed += nl as i64;
    }
    cur
}

pub fn handle_tcl_special(
    _kind: u8,
    _spec: &Spec,
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    if *line_state == STATE_NONE {
        finish_line_comment(content, i + 1, line_state, acc)
    } else {
        *line_state |= STATE_CODE;
        i + 1
    }
}

pub fn handle_tex_special(
    _kind: u8,
    _spec: &Spec,
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    let mut bs = 0usize;
    let mut k = i;
    while k > 0 && content[k - 1] == b'\\' {
        bs += 1;
        k -= 1;
    }
    if bs % 2 == 1 {
        *line_state |= STATE_CODE;
        i + 1
    } else {
        finish_line_comment(content, i + 1, line_state, acc)
    }
}

pub fn handle_vala_special(
    _kind: u8,
    _spec: &Spec,
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    acc: &mut ParseResult<'_>,
) -> usize {
    *line_state |= STATE_CODE;
    if i + 1 < content.len() && content[i + 1] == b'"' {
        handle_triple_or_quoted_literal(content, i + 1, b'"', line_state, acc)
    } else {
        i + 1
    }
}

pub fn handle_zig_special(
    _kind: u8,
    _spec: &Spec,
    content: &[u8],
    i: usize,
    line_state: &mut u8,
    _acc: &mut ParseResult<'_>,
) -> usize {
    *line_state |= STATE_CODE;
    if i + 1 < content.len() && content[i + 1] == b'\\' {
        return match find_byte_avx2(&content[i + 2..], b'\n') {
            Some(pos) => i + 2 + pos,
            None => content.len(),
        };
    }
    i + 1
}
