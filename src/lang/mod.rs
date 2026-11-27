mod custom;
mod lexer;
mod specs;

use std::sync::LazyLock;

use lexer::{parse_into as lexer_parse_into, ParseResult, Spec};
#[cfg(test)]
use lexer::{
    count_newlines_avx2, find_byte_avx2, find_star_slash, skip_html_comment,
    skip_ident_cont_avx2, skip_js_ident_cont_avx2, skip_line_comment, skip_literal,
    skip_non_tokens_with_lut_avx2, IDENT_CONT, JS_IDENT_CONT, TOK_CODE,
};

pub mod objc {
    pub use super::custom::is_objc_file;
}

pub mod d {
    pub use super::custom::is_d_dep_file;
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LangId {
    C = 0,
    Cpp = 1,
    Rust = 2,
    Python = 3,
    Perl = 4,
    Go = 5,
    Zig = 6,
    Odin = 7,
    JavaScript = 8,
    TypeScript = 9,
    Lua = 10,
    Java = 11,
    CSharp = 12,
    Ruby = 13,
    Php = 14,
    Swift = 15,
    Kotlin = 16,
    Bash = 17,
    Sql = 18,
    Dart = 19,
    Scala = 20,
    Haskell = 21,
    OCaml = 22,
    Gleam = 23,
    D = 24,
    Nim = 25,
    Fortran = 26,
    Elixir = 27,
    Erlang = 28,
    Julia = 29,
    R = 30,
    Matlab = 31,
    Solidity = 32,
    FSharp = 33,
    Mojo = 34,
    Verilog = 35,
    Cuda = 36,
    Wgsl = 37,
    Ada = 38,
    Groovy = 39,
    Clojure = 40,
    Assembly = 41,
    Tcl = 42,
    Scheme = 43,
    Json = 44,
    Toml = 45,
    Yaml = 46,
    Dockerfile = 47,
    Makefile = 48,
    CMake = 49,
    Glsl = 50,
    Hlsl = 51,
    ObjectiveC = 52,
    V = 53,
    CommonLisp = 54,
    Pascal = 55,
    PowerShell = 56,
    Fish = 57,
    Awk = 58,
    Hare = 59,
    Html = 60,
    Xml = 61,
    Css = 62,
    Graphql = 63,
    Protobuf = 64,
    Cobol = 65,
    Vhdl = 66,
    CHeader = 67,
    CppHeader = 68,
    Sass = 69,
    Nix = 70,
    Hcl = 71,
    Llvm = 72,
    Wat = 73,
    Tex = 74,
    Elm = 75,
    PureScript = 76,
    Racket = 77,
    Sml = 78,
    SystemVerilog = 79,
    Meson = 80,
    Starlark = 81,
    Justfile = 82,
    Svelte = 83,
    Vue = 84,
    Astro = 85,
    ObjectiveCpp = 86,
    ActionScript = 87,
    Apex = 88,
    AutoHotkey = 89,
    Crystal = 90,
    Vala = 91,
    Chapel = 92,
    Pony = 93,
    Ballerina = 94,
    CoffeeScript = 95,
    Less = 96,
    VimScript = 97,
    Batch = 98,
    Haxe = 99,
    Qml = 100,
    Ron = 101,
    Thrift = 102,
    Prisma = 103,
    Kdl = 104,
    CapnProto = 105,
    Cue = 106,
    Jsonnet = 107,
    Dhall = 108,
    Nickel = 109,
    Bicep = 110,
    Wit = 111,
    Move = 112,
    Cairo = 113,
    Vyper = 114,
    Fennel = 115,
    Hy = 116,
    EmacsLisp = 117,
    Raku = 118,
    Forth = 119,
    Smalltalk = 120,
    Wren = 121,
    FlatBuffers = 122,
    Smithy = 123,
    Janet = 124,
    Idris = 125,
    Modelica = 126,
    Stan = 127,
    Shen = 128,
    Firrtl = 129,
    Abap = 130,
    Stata = 131,
    GDScript = 132,
    Prolog = 133,
    Agda = 134,
    OpenCL = 135,
    PostScript = 136,
    Grain = 137,
    Prql = 138,
    Q = 139,
    Slang = 140,
    AutoIt = 141,
    Lean = 142,
    Uiua = 143,
    Bqn = 144,
    Cypher = 145,
    Gherkin = 146,
    Eiffel = 147,
    SuperCollider = 148,
    Red = 149,
    Koka = 150,
    Bluespec = 151,
    Modula2 = 152,
    Rexx = 153,
    Rebol = 154,
    Factor = 155,
    Logtalk = 156,
    Sparql = 157,
    Chuck = 158,
    Io = 159,
    Pike = 160,
    Dylan = 161,
    OpenSCAD = 162,
    P4 = 163,
    Alloy = 164,
    AppleScript = 165,
    Carp = 166,
    LiveScript = 167,
    MoonScript = 168,
    Modula3 = 169,
    Oberon = 170,
    Clean = 171,
    HolyC = 172,
    Clarity = 173,
    Pawn = 174,
    BlitzMax = 175,
    Asymptote = 176,
    Gnuplot = 177,
    Processing = 178,
    Mlir = 179,
    Txl = 180,
    Pact = 181,
    Arduino = 182,
    Vba = 183,
    Ceylon = 184,
    Fantom = 185,
    Xtend = 186,
    Abnf = 187,
    Al = 188,
    JLang = 189,
    Spice = 190,
    Ats = 191,
}

pub const LANG_COUNT: usize = 192;
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct LangMask(pub [u128; 2]);

impl LangMask {
    pub const ZERO: Self = Self([0, 0]);
    pub const ALL: Self = {
        let mut m = [0u128; 2];
        let mut i = 0;
        while i < LANG_COUNT {
            m[i / 128] |= 1u128 << (i % 128);
            i += 1;
        }
        Self(m)
    };

    #[inline(always)]
    pub const fn from_lang(lang: LangId) -> Self {
        let idx = lang as usize;
        let mut m = [0u128; 2];
        m[idx / 128] = 1u128 << (idx % 128);
        Self(m)
    }

    #[inline(always)]
    pub const fn has(self, lang: LangId) -> bool {
        let idx = lang as usize;
        (self.0[idx / 128] & (1u128 << (idx % 128))) != 0
    }

    #[inline(always)]
    pub const fn is_empty(self) -> bool {
        self.0[0] == 0 && self.0[1] == 0
    }

    #[allow(dead_code)]
    #[inline(always)]
    pub const fn intersects(self, other: Self) -> bool {
        (self.0[0] & other.0[0]) != 0 || (self.0[1] & other.0[1]) != 0
    }
}

impl std::ops::BitOr for LangMask {
    type Output = Self;
    #[inline(always)]
    fn bitor(self, rhs: Self) -> Self {
        Self([self.0[0] | rhs.0[0], self.0[1] | rhs.0[1]])
    }
}

impl std::ops::BitOrAssign for LangMask {
    #[inline(always)]
    fn bitor_assign(&mut self, rhs: Self) {
        self.0[0] |= rhs.0[0];
        self.0[1] |= rhs.0[1];
    }
}

impl std::ops::BitAnd for LangMask {
    type Output = Self;
    #[inline(always)]
    fn bitand(self, rhs: Self) -> Self {
        Self([self.0[0] & rhs.0[0], self.0[1] & rhs.0[1]])
    }
}

impl std::ops::BitAndAssign for LangMask {
    #[inline(always)]
    fn bitand_assign(&mut self, rhs: Self) {
        self.0[0] &= rhs.0[0];
        self.0[1] &= rhs.0[1];
    }
}

impl std::ops::Not for LangMask {
    type Output = Self;
    #[inline(always)]
    fn not(self) -> Self {
        Self([!self.0[0], !self.0[1]])
    }
}

pub const LANG_ALL_MASK: LangMask = LangMask::ALL;
#[allow(dead_code)]
pub const LANG_ELM_MASK: LangMask = LangMask::from_lang(LangId::Elm);
#[allow(dead_code)]
pub const LANG_PURESCRIPT_MASK: LangMask = LangMask::from_lang(LangId::PureScript);
#[allow(dead_code)]
pub const LANG_RACKET_MASK: LangMask = LangMask::from_lang(LangId::Racket);
#[allow(dead_code)]
pub const LANG_SML_MASK: LangMask = LangMask::from_lang(LangId::Sml);
#[allow(dead_code)]
pub const LANG_SYSTEMVERILOG_MASK: LangMask = LangMask::from_lang(LangId::SystemVerilog);
#[allow(dead_code)]
pub const LANG_MESON_MASK: LangMask = LangMask::from_lang(LangId::Meson);
#[allow(dead_code)]
pub const LANG_STARLARK_MASK: LangMask = LangMask::from_lang(LangId::Starlark);
#[allow(dead_code)]
pub const LANG_JUSTFILE_MASK: LangMask = LangMask::from_lang(LangId::Justfile);
#[allow(dead_code)]
pub const LANG_SVELTE_MASK: LangMask = LangMask::from_lang(LangId::Svelte);
#[allow(dead_code)]
pub const LANG_VUE_MASK: LangMask = LangMask::from_lang(LangId::Vue);
#[allow(dead_code)]
pub const LANG_ASTRO_MASK: LangMask = LangMask::from_lang(LangId::Astro);
#[allow(dead_code)]
pub const LANG_OBJECTIVECPP_MASK: LangMask = LangMask::from_lang(LangId::ObjectiveCpp);
#[allow(dead_code)]
pub const LANG_ACTIONSCRIPT_MASK: LangMask = LangMask::from_lang(LangId::ActionScript);
#[allow(dead_code)]
pub const LANG_APEX_MASK: LangMask = LangMask::from_lang(LangId::Apex);
#[allow(dead_code)]
pub const LANG_AUTOHOTKEY_MASK: LangMask = LangMask::from_lang(LangId::AutoHotkey);
#[allow(dead_code)]
pub const LANG_CRYSTAL_MASK: LangMask = LangMask::from_lang(LangId::Crystal);
#[allow(dead_code)]
pub const LANG_VALA_MASK: LangMask = LangMask::from_lang(LangId::Vala);
#[allow(dead_code)]
pub const LANG_CHAPEL_MASK: LangMask = LangMask::from_lang(LangId::Chapel);
#[allow(dead_code)]
pub const LANG_PONY_MASK: LangMask = LangMask::from_lang(LangId::Pony);
#[allow(dead_code)]
pub const LANG_BALLERINA_MASK: LangMask = LangMask::from_lang(LangId::Ballerina);
#[allow(dead_code)]
pub const LANG_COFFEESCRIPT_MASK: LangMask = LangMask::from_lang(LangId::CoffeeScript);
#[allow(dead_code)]
pub const LANG_LESS_MASK: LangMask = LangMask::from_lang(LangId::Less);
#[allow(dead_code)]
pub const LANG_VIMSCRIPT_MASK: LangMask = LangMask::from_lang(LangId::VimScript);
#[allow(dead_code)]
pub const LANG_BATCH_MASK: LangMask = LangMask::from_lang(LangId::Batch);
#[allow(dead_code)]
pub const LANG_HAXE_MASK: LangMask = LangMask::from_lang(LangId::Haxe);
#[allow(dead_code)]
pub const LANG_QML_MASK: LangMask = LangMask::from_lang(LangId::Qml);
#[allow(dead_code)]
pub const LANG_RON_MASK: LangMask = LangMask::from_lang(LangId::Ron);
#[allow(dead_code)]
pub const LANG_THRIFT_MASK: LangMask = LangMask::from_lang(LangId::Thrift);
#[allow(dead_code)]
pub const LANG_PRISMA_MASK: LangMask = LangMask::from_lang(LangId::Prisma);
#[allow(dead_code)]
pub const LANG_KDL_MASK: LangMask = LangMask::from_lang(LangId::Kdl);
#[allow(dead_code)]
pub const LANG_CAPNPROTO_MASK: LangMask = LangMask::from_lang(LangId::CapnProto);
#[allow(dead_code)]
pub const LANG_CUE_MASK: LangMask = LangMask::from_lang(LangId::Cue);
#[allow(dead_code)]
pub const LANG_JSONNET_MASK: LangMask = LangMask::from_lang(LangId::Jsonnet);
#[allow(dead_code)]
pub const LANG_DHALL_MASK: LangMask = LangMask::from_lang(LangId::Dhall);
#[allow(dead_code)]
pub const LANG_NICKEL_MASK: LangMask = LangMask::from_lang(LangId::Nickel);
#[allow(dead_code)]
pub const LANG_BICEP_MASK: LangMask = LangMask::from_lang(LangId::Bicep);
#[allow(dead_code)]
pub const LANG_WIT_MASK: LangMask = LangMask::from_lang(LangId::Wit);
#[allow(dead_code)]
pub const LANG_MOVE_MASK: LangMask = LangMask::from_lang(LangId::Move);
#[allow(dead_code)]
pub const LANG_CAIRO_MASK: LangMask = LangMask::from_lang(LangId::Cairo);
#[allow(dead_code)]
pub const LANG_VYPER_MASK: LangMask = LangMask::from_lang(LangId::Vyper);
#[allow(dead_code)]
pub const LANG_FENNEL_MASK: LangMask = LangMask::from_lang(LangId::Fennel);
#[allow(dead_code)]
pub const LANG_HY_MASK: LangMask = LangMask::from_lang(LangId::Hy);
#[allow(dead_code)]
pub const LANG_EMACSLISP_MASK: LangMask = LangMask::from_lang(LangId::EmacsLisp);
#[allow(dead_code)]
pub const LANG_RAKU_MASK: LangMask = LangMask::from_lang(LangId::Raku);
#[allow(dead_code)]
pub const LANG_FORTH_MASK: LangMask = LangMask::from_lang(LangId::Forth);
#[allow(dead_code)]
pub const LANG_SMALLTALK_MASK: LangMask = LangMask::from_lang(LangId::Smalltalk);
#[allow(dead_code)]
pub const LANG_WREN_MASK: LangMask = LangMask::from_lang(LangId::Wren);
#[allow(dead_code)]
pub const LANG_FLATBUFFERS_MASK: LangMask = LangMask::from_lang(LangId::FlatBuffers);
#[allow(dead_code)]
pub const LANG_SMITHY_MASK: LangMask = LangMask::from_lang(LangId::Smithy);
#[allow(dead_code)]
pub const LANG_JANET_MASK: LangMask = LangMask::from_lang(LangId::Janet);
#[allow(dead_code)]
pub const LANG_IDRIS_MASK: LangMask = LangMask::from_lang(LangId::Idris);
#[allow(dead_code)]
pub const LANG_MODELICA_MASK: LangMask = LangMask::from_lang(LangId::Modelica);
#[allow(dead_code)]
pub const LANG_STAN_MASK: LangMask = LangMask::from_lang(LangId::Stan);
#[allow(dead_code)]
pub const LANG_SHEN_MASK: LangMask = LangMask::from_lang(LangId::Shen);
#[allow(dead_code)]
pub const LANG_FIRRTL_MASK: LangMask = LangMask::from_lang(LangId::Firrtl);
#[allow(dead_code)]
pub const LANG_ABAP_MASK: LangMask = LangMask::from_lang(LangId::Abap);
#[allow(dead_code)]
pub const LANG_STATA_MASK: LangMask = LangMask::from_lang(LangId::Stata);
#[allow(dead_code)]
pub const LANG_GDSCRIPT_MASK: LangMask = LangMask::from_lang(LangId::GDScript);
#[allow(dead_code)]
pub const LANG_PROLOG_MASK: LangMask = LangMask::from_lang(LangId::Prolog);
#[allow(dead_code)]
pub const LANG_AGDA_MASK: LangMask = LangMask::from_lang(LangId::Agda);
#[allow(dead_code)]
pub const LANG_OPENCL_MASK: LangMask = LangMask::from_lang(LangId::OpenCL);
#[allow(dead_code)]
pub const LANG_POSTSCRIPT_MASK: LangMask = LangMask::from_lang(LangId::PostScript);
#[allow(dead_code)]
pub const LANG_GRAIN_MASK: LangMask = LangMask::from_lang(LangId::Grain);
#[allow(dead_code)]
pub const LANG_PRQL_MASK: LangMask = LangMask::from_lang(LangId::Prql);
#[allow(dead_code)]
pub const LANG_Q_MASK: LangMask = LangMask::from_lang(LangId::Q);
#[allow(dead_code)]
pub const LANG_SLANG_MASK: LangMask = LangMask::from_lang(LangId::Slang);
#[allow(dead_code)]
pub const LANG_AUTOIT_MASK: LangMask = LangMask::from_lang(LangId::AutoIt);
#[allow(dead_code)]
pub const LANG_LEAN_MASK: LangMask = LangMask::from_lang(LangId::Lean);
#[allow(dead_code)]
pub const LANG_UIUA_MASK: LangMask = LangMask::from_lang(LangId::Uiua);
#[allow(dead_code)]
pub const LANG_BQN_MASK: LangMask = LangMask::from_lang(LangId::Bqn);
#[allow(dead_code)]
pub const LANG_CYPHER_MASK: LangMask = LangMask::from_lang(LangId::Cypher);
#[allow(dead_code)]
pub const LANG_GHERKIN_MASK: LangMask = LangMask::from_lang(LangId::Gherkin);
#[allow(dead_code)]
pub const LANG_EIFFEL_MASK: LangMask = LangMask::from_lang(LangId::Eiffel);
#[allow(dead_code)]
pub const LANG_SUPERCOLLIDER_MASK: LangMask = LangMask::from_lang(LangId::SuperCollider);
#[allow(dead_code)]
pub const LANG_RED_MASK: LangMask = LangMask::from_lang(LangId::Red);
#[allow(dead_code)]
pub const LANG_KOKA_MASK: LangMask = LangMask::from_lang(LangId::Koka);
#[allow(dead_code)]
pub const LANG_BLUESPEC_MASK: LangMask = LangMask::from_lang(LangId::Bluespec);
#[allow(dead_code)]
pub const LANG_MODULA2_MASK: LangMask = LangMask::from_lang(LangId::Modula2);
#[allow(dead_code)]
pub const LANG_REXX_MASK: LangMask = LangMask::from_lang(LangId::Rexx);
#[allow(dead_code)]
pub const LANG_REBOL_MASK: LangMask = LangMask::from_lang(LangId::Rebol);
#[allow(dead_code)]
pub const LANG_FACTOR_MASK: LangMask = LangMask::from_lang(LangId::Factor);
#[allow(dead_code)]
pub const LANG_LOGTALK_MASK: LangMask = LangMask::from_lang(LangId::Logtalk);
#[allow(dead_code)]
pub const LANG_SPARQL_MASK: LangMask = LangMask::from_lang(LangId::Sparql);
#[allow(dead_code)]
pub const LANG_CHUCK_MASK: LangMask = LangMask::from_lang(LangId::Chuck);
#[allow(dead_code)]
pub const LANG_IO_MASK: LangMask = LangMask::from_lang(LangId::Io);
#[allow(dead_code)]
pub const LANG_PIKE_MASK: LangMask = LangMask::from_lang(LangId::Pike);
#[allow(dead_code)]
pub const LANG_DYLAN_MASK: LangMask = LangMask::from_lang(LangId::Dylan);
#[allow(dead_code)]
pub const LANG_OPENSCAD_MASK: LangMask = LangMask::from_lang(LangId::OpenSCAD);
#[allow(dead_code)]
pub const LANG_P4_MASK: LangMask = LangMask::from_lang(LangId::P4);
#[allow(dead_code)]
pub const LANG_ALLOY_MASK: LangMask = LangMask::from_lang(LangId::Alloy);
#[allow(dead_code)]
pub const LANG_APPLESCRIPT_MASK: LangMask = LangMask::from_lang(LangId::AppleScript);
#[allow(dead_code)]
pub const LANG_CARP_MASK: LangMask = LangMask::from_lang(LangId::Carp);
#[allow(dead_code)]
pub const LANG_LIVESCRIPT_MASK: LangMask = LangMask::from_lang(LangId::LiveScript);
#[allow(dead_code)]
pub const LANG_MOONSCRIPT_MASK: LangMask = LangMask::from_lang(LangId::MoonScript);
#[allow(dead_code)]
pub const LANG_MODULA3_MASK: LangMask = LangMask::from_lang(LangId::Modula3);
#[allow(dead_code)]
pub const LANG_OBERON_MASK: LangMask = LangMask::from_lang(LangId::Oberon);
#[allow(dead_code)]
pub const LANG_CLEAN_MASK: LangMask = LangMask::from_lang(LangId::Clean);
#[allow(dead_code)]
pub const LANG_HOLYC_MASK: LangMask = LangMask::from_lang(LangId::HolyC);
#[allow(dead_code)]
pub const LANG_CLARITY_MASK: LangMask = LangMask::from_lang(LangId::Clarity);
#[allow(dead_code)]
pub const LANG_PAWN_MASK: LangMask = LangMask::from_lang(LangId::Pawn);
#[allow(dead_code)]
pub const LANG_BLITZMAX_MASK: LangMask = LangMask::from_lang(LangId::BlitzMax);
#[allow(dead_code)]
pub const LANG_ASYMPTOTE_MASK: LangMask = LangMask::from_lang(LangId::Asymptote);
#[allow(dead_code)]
pub const LANG_GNUPLOT_MASK: LangMask = LangMask::from_lang(LangId::Gnuplot);
#[allow(dead_code)]
pub const LANG_PROCESSING_MASK: LangMask = LangMask::from_lang(LangId::Processing);
#[allow(dead_code)]
pub const LANG_MLIR_MASK: LangMask = LangMask::from_lang(LangId::Mlir);
#[allow(dead_code)]
pub const LANG_TXL_MASK: LangMask = LangMask::from_lang(LangId::Txl);
#[allow(dead_code)]
pub const LANG_PACT_MASK: LangMask = LangMask::from_lang(LangId::Pact);
#[allow(dead_code)]
pub const LANG_ARDUINO_MASK: LangMask = LangMask::from_lang(LangId::Arduino);
#[allow(dead_code)]
pub const LANG_VBA_MASK: LangMask = LangMask::from_lang(LangId::Vba);
#[allow(dead_code)]
pub const LANG_CEYLON_MASK: LangMask = LangMask::from_lang(LangId::Ceylon);
#[allow(dead_code)]
pub const LANG_FANTOM_MASK: LangMask = LangMask::from_lang(LangId::Fantom);
#[allow(dead_code)]
pub const LANG_XTEND_MASK: LangMask = LangMask::from_lang(LangId::Xtend);
#[allow(dead_code)]
pub const LANG_ABNF_MASK: LangMask = LangMask::from_lang(LangId::Abnf);
#[allow(dead_code)]
pub const LANG_AL_MASK: LangMask = LangMask::from_lang(LangId::Al);
#[allow(dead_code)]
pub const LANG_JLANG_MASK: LangMask = LangMask::from_lang(LangId::JLang);
#[allow(dead_code)]
pub const LANG_SPICE_MASK: LangMask = LangMask::from_lang(LangId::Spice);
#[allow(dead_code)]
pub const LANG_ATS_MASK: LangMask = LangMask::from_lang(LangId::Ats);
#[allow(dead_code)]
pub const LANG_C_MASK: LangMask = LangMask::from_lang(LangId::C);
#[allow(dead_code)]
pub const LANG_CPP_MASK: LangMask = LangMask::from_lang(LangId::Cpp);
#[allow(dead_code)]
pub const LANG_RUST_MASK: LangMask = LangMask::from_lang(LangId::Rust);
#[allow(dead_code)]
pub const LANG_PYTHON_MASK: LangMask = LangMask::from_lang(LangId::Python);
#[allow(dead_code)]
pub const LANG_PERL_MASK: LangMask = LangMask::from_lang(LangId::Perl);
#[allow(dead_code)]
pub const LANG_GO_MASK: LangMask = LangMask::from_lang(LangId::Go);
#[allow(dead_code)]
pub const LANG_ZIG_MASK: LangMask = LangMask::from_lang(LangId::Zig);
#[allow(dead_code)]
pub const LANG_ODIN_MASK: LangMask = LangMask::from_lang(LangId::Odin);
#[allow(dead_code)]
pub const LANG_JAVASCRIPT_MASK: LangMask = LangMask::from_lang(LangId::JavaScript);
#[allow(dead_code)]
pub const LANG_TYPESCRIPT_MASK: LangMask = LangMask::from_lang(LangId::TypeScript);
#[allow(dead_code)]
pub const LANG_LUA_MASK: LangMask = LangMask::from_lang(LangId::Lua);
#[allow(dead_code)]
pub const LANG_JAVA_MASK: LangMask = LangMask::from_lang(LangId::Java);
#[allow(dead_code)]
pub const LANG_CSHARP_MASK: LangMask = LangMask::from_lang(LangId::CSharp);
#[allow(dead_code)]
pub const LANG_RUBY_MASK: LangMask = LangMask::from_lang(LangId::Ruby);
#[allow(dead_code)]
pub const LANG_PHP_MASK: LangMask = LangMask::from_lang(LangId::Php);
#[allow(dead_code)]
pub const LANG_SWIFT_MASK: LangMask = LangMask::from_lang(LangId::Swift);
#[allow(dead_code)]
pub const LANG_KOTLIN_MASK: LangMask = LangMask::from_lang(LangId::Kotlin);
#[allow(dead_code)]
pub const LANG_BASH_MASK: LangMask = LangMask::from_lang(LangId::Bash);
#[allow(dead_code)]
pub const LANG_SQL_MASK: LangMask = LangMask::from_lang(LangId::Sql);
#[allow(dead_code)]
pub const LANG_DART_MASK: LangMask = LangMask::from_lang(LangId::Dart);
#[allow(dead_code)]
pub const LANG_SCALA_MASK: LangMask = LangMask::from_lang(LangId::Scala);
#[allow(dead_code)]
pub const LANG_HASKELL_MASK: LangMask = LangMask::from_lang(LangId::Haskell);
#[allow(dead_code)]
pub const LANG_OCAML_MASK: LangMask = LangMask::from_lang(LangId::OCaml);
#[allow(dead_code)]
pub const LANG_GLEAM_MASK: LangMask = LangMask::from_lang(LangId::Gleam);
#[allow(dead_code)]
pub const LANG_D_MASK: LangMask = LangMask::from_lang(LangId::D);
#[allow(dead_code)]
pub const LANG_NIM_MASK: LangMask = LangMask::from_lang(LangId::Nim);
#[allow(dead_code)]
pub const LANG_FORTRAN_MASK: LangMask = LangMask::from_lang(LangId::Fortran);
#[allow(dead_code)]
pub const LANG_ELIXIR_MASK: LangMask = LangMask::from_lang(LangId::Elixir);
#[allow(dead_code)]
pub const LANG_ERLANG_MASK: LangMask = LangMask::from_lang(LangId::Erlang);
#[allow(dead_code)]
pub const LANG_JULIA_MASK: LangMask = LangMask::from_lang(LangId::Julia);
#[allow(dead_code)]
pub const LANG_R_MASK: LangMask = LangMask::from_lang(LangId::R);
#[allow(dead_code)]
pub const LANG_MATLAB_MASK: LangMask = LangMask::from_lang(LangId::Matlab);
#[allow(dead_code)]
pub const LANG_SOLIDITY_MASK: LangMask = LangMask::from_lang(LangId::Solidity);
#[allow(dead_code)]
pub const LANG_FSHARP_MASK: LangMask = LangMask::from_lang(LangId::FSharp);
#[allow(dead_code)]
pub const LANG_MOJO_MASK: LangMask = LangMask::from_lang(LangId::Mojo);
#[allow(dead_code)]
pub const LANG_VERILOG_MASK: LangMask = LangMask::from_lang(LangId::Verilog);
#[allow(dead_code)]
pub const LANG_CUDA_MASK: LangMask = LangMask::from_lang(LangId::Cuda);
#[allow(dead_code)]
pub const LANG_WGSL_MASK: LangMask = LangMask::from_lang(LangId::Wgsl);
#[allow(dead_code)]
pub const LANG_ADA_MASK: LangMask = LangMask::from_lang(LangId::Ada);
#[allow(dead_code)]
pub const LANG_GROOVY_MASK: LangMask = LangMask::from_lang(LangId::Groovy);
#[allow(dead_code)]
pub const LANG_CLOJURE_MASK: LangMask = LangMask::from_lang(LangId::Clojure);
#[allow(dead_code)]
pub const LANG_ASSEMBLY_MASK: LangMask = LangMask::from_lang(LangId::Assembly);
#[allow(dead_code)]
pub const LANG_TCL_MASK: LangMask = LangMask::from_lang(LangId::Tcl);
#[allow(dead_code)]
pub const LANG_SCHEME_MASK: LangMask = LangMask::from_lang(LangId::Scheme);
#[allow(dead_code)]
pub const LANG_JSON_MASK: LangMask = LangMask::from_lang(LangId::Json);
#[allow(dead_code)]
pub const LANG_TOML_MASK: LangMask = LangMask::from_lang(LangId::Toml);
#[allow(dead_code)]
pub const LANG_YAML_MASK: LangMask = LangMask::from_lang(LangId::Yaml);
#[allow(dead_code)]
pub const LANG_DOCKERFILE_MASK: LangMask = LangMask::from_lang(LangId::Dockerfile);
#[allow(dead_code)]
pub const LANG_MAKEFILE_MASK: LangMask = LangMask::from_lang(LangId::Makefile);
#[allow(dead_code)]
pub const LANG_CMAKE_MASK: LangMask = LangMask::from_lang(LangId::CMake);
#[allow(dead_code)]
pub const LANG_GLSL_MASK: LangMask = LangMask::from_lang(LangId::Glsl);
#[allow(dead_code)]
pub const LANG_HLSL_MASK: LangMask = LangMask::from_lang(LangId::Hlsl);
#[allow(dead_code)]
pub const LANG_OBJECTIVEC_MASK: LangMask = LangMask::from_lang(LangId::ObjectiveC);
#[allow(dead_code)]
pub const LANG_V_MASK: LangMask = LangMask::from_lang(LangId::V);
#[allow(dead_code)]
pub const LANG_COMMONLISP_MASK: LangMask = LangMask::from_lang(LangId::CommonLisp);
#[allow(dead_code)]
pub const LANG_PASCAL_MASK: LangMask = LangMask::from_lang(LangId::Pascal);
#[allow(dead_code)]
pub const LANG_POWERSHELL_MASK: LangMask = LangMask::from_lang(LangId::PowerShell);
#[allow(dead_code)]
pub const LANG_FISH_MASK: LangMask = LangMask::from_lang(LangId::Fish);
#[allow(dead_code)]
pub const LANG_AWK_MASK: LangMask = LangMask::from_lang(LangId::Awk);
#[allow(dead_code)]
pub const LANG_HARE_MASK: LangMask = LangMask::from_lang(LangId::Hare);
#[allow(dead_code)]
pub const LANG_HTML_MASK: LangMask = LangMask::from_lang(LangId::Html);
#[allow(dead_code)]
pub const LANG_XML_MASK: LangMask = LangMask::from_lang(LangId::Xml);
#[allow(dead_code)]
pub const LANG_CSS_MASK: LangMask = LangMask::from_lang(LangId::Css);
#[allow(dead_code)]
pub const LANG_GRAPHQL_MASK: LangMask = LangMask::from_lang(LangId::Graphql);
#[allow(dead_code)]
pub const LANG_PROTOBUF_MASK: LangMask = LangMask::from_lang(LangId::Protobuf);
#[allow(dead_code)]
pub const LANG_COBOL_MASK: LangMask = LangMask::from_lang(LangId::Cobol);
#[allow(dead_code)]
pub const LANG_VHDL_MASK: LangMask = LangMask::from_lang(LangId::Vhdl);
#[allow(dead_code)]
pub const LANG_CHEADER_MASK: LangMask = LangMask::from_lang(LangId::CHeader);
#[allow(dead_code)]
pub const LANG_CPPHEADER_MASK: LangMask = LangMask::from_lang(LangId::CppHeader);
#[allow(dead_code)]
pub const LANG_SASS_MASK: LangMask = LangMask::from_lang(LangId::Sass);
#[allow(dead_code)]
pub const LANG_NIX_MASK: LangMask = LangMask::from_lang(LangId::Nix);
#[allow(dead_code)]
pub const LANG_HCL_MASK: LangMask = LangMask::from_lang(LangId::Hcl);
#[allow(dead_code)]
pub const LANG_LLVM_MASK: LangMask = LangMask::from_lang(LangId::Llvm);
#[allow(dead_code)]
pub const LANG_WAT_MASK: LangMask = LangMask::from_lang(LangId::Wat);
#[allow(dead_code)]
pub const LANG_TEX_MASK: LangMask = LangMask::from_lang(LangId::Tex);

pub const ALL_LANGS: [LangId; LANG_COUNT] = [
    LangId::C,
    LangId::Cpp,
    LangId::Rust,
    LangId::Python,
    LangId::Perl,
    LangId::Go,
    LangId::Zig,
    LangId::Odin,
    LangId::JavaScript,
    LangId::TypeScript,
    LangId::Lua,
    LangId::Java,
    LangId::CSharp,
    LangId::Ruby,
    LangId::Php,
    LangId::Swift,
    LangId::Kotlin,
    LangId::Bash,
    LangId::Sql,
    LangId::Dart,
    LangId::Scala,
    LangId::Haskell,
    LangId::OCaml,
    LangId::Gleam,
    LangId::D,
    LangId::Nim,
    LangId::Fortran,
    LangId::Elixir,
    LangId::Erlang,
    LangId::Julia,
    LangId::R,
    LangId::Matlab,
    LangId::Solidity,
    LangId::FSharp,
    LangId::Mojo,
    LangId::Verilog,
    LangId::Cuda,
    LangId::Wgsl,
    LangId::Ada,
    LangId::Groovy,
    LangId::Clojure,
    LangId::Assembly,
    LangId::Tcl,
    LangId::Scheme,
    LangId::Json,
    LangId::Toml,
    LangId::Yaml,
    LangId::Dockerfile,
    LangId::Makefile,
    LangId::CMake,
    LangId::Glsl,
    LangId::Hlsl,
    LangId::ObjectiveC,
    LangId::V,
    LangId::CommonLisp,
    LangId::Pascal,
    LangId::PowerShell,
    LangId::Fish,
    LangId::Awk,
    LangId::Hare,
    LangId::Html,
    LangId::Xml,
    LangId::Css,
    LangId::Graphql,
    LangId::Protobuf,
    LangId::Cobol,
    LangId::Vhdl,
    LangId::CHeader,
    LangId::CppHeader,
    LangId::Sass,
    LangId::Nix,
    LangId::Hcl,
    LangId::Llvm,
    LangId::Wat,
    LangId::Tex,
    LangId::Elm,
    LangId::PureScript,
    LangId::Racket,
    LangId::Sml,
    LangId::SystemVerilog,
    LangId::Meson,
    LangId::Starlark,
    LangId::Justfile,
    LangId::Svelte,
    LangId::Vue,
    LangId::Astro,
    LangId::ObjectiveCpp,
    LangId::ActionScript,
    LangId::Apex,
    LangId::AutoHotkey,
    LangId::Crystal,
    LangId::Vala,
    LangId::Chapel,
    LangId::Pony,
    LangId::Ballerina,
    LangId::CoffeeScript,
    LangId::Less,
    LangId::VimScript,
    LangId::Batch,
    LangId::Haxe,
    LangId::Qml,
    LangId::Ron,
    LangId::Thrift,
    LangId::Prisma,
    LangId::Kdl,
    LangId::CapnProto,
    LangId::Cue,
    LangId::Jsonnet,
    LangId::Dhall,
    LangId::Nickel,
    LangId::Bicep,
    LangId::Wit,
    LangId::Move,
    LangId::Cairo,
    LangId::Vyper,
    LangId::Fennel,
    LangId::Hy,
    LangId::EmacsLisp,
    LangId::Raku,
    LangId::Forth,
    LangId::Smalltalk,
    LangId::Wren,
    LangId::FlatBuffers,
    LangId::Smithy,
    LangId::Janet,
    LangId::Idris,
    LangId::Modelica,
    LangId::Stan,
    LangId::Shen,
    LangId::Firrtl,
    LangId::Abap,
    LangId::Stata,
    LangId::GDScript,
    LangId::Prolog,
    LangId::Agda,
    LangId::OpenCL,
    LangId::PostScript,
    LangId::Grain,
    LangId::Prql,
    LangId::Q,
    LangId::Slang,
    LangId::AutoIt,
    LangId::Lean,
    LangId::Uiua,
    LangId::Bqn,
    LangId::Cypher,
    LangId::Gherkin,
    LangId::Eiffel,
    LangId::SuperCollider,
    LangId::Red,
    LangId::Koka,
    LangId::Bluespec,
    LangId::Modula2,
    LangId::Rexx,
    LangId::Rebol,
    LangId::Factor,
    LangId::Logtalk,
    LangId::Sparql,
    LangId::Chuck,
    LangId::Io,
    LangId::Pike,
    LangId::Dylan,
    LangId::OpenSCAD,
    LangId::P4,
    LangId::Alloy,
    LangId::AppleScript,
    LangId::Carp,
    LangId::LiveScript,
    LangId::MoonScript,
    LangId::Modula3,
    LangId::Oberon,
    LangId::Clean,
    LangId::HolyC,
    LangId::Clarity,
    LangId::Pawn,
    LangId::BlitzMax,
    LangId::Asymptote,
    LangId::Gnuplot,
    LangId::Processing,
    LangId::Mlir,
    LangId::Txl,
    LangId::Pact,
    LangId::Arduino,
    LangId::Vba,
    LangId::Ceylon,
    LangId::Fantom,
    LangId::Xtend,
    LangId::Abnf,
    LangId::Al,
    LangId::JLang,
    LangId::Spice,
    LangId::Ats,
];

const _: () = assert!(LANG_COUNT > 0 && LANG_COUNT <= 256);
const _: () = assert!(ALL_LANGS.len() == LANG_COUNT);
const _: () = {
    let mut i = 0;
    while i < LANG_COUNT {
        assert!(ALL_LANGS[i] as usize == i);
        i += 1;
    }
};

impl LangId {
    #[inline(always)]
    pub const fn name(self) -> &'static str {
        match self {
            Self::C => "C",
            Self::Cpp => "C++",
            Self::Rust => "Rust",
            Self::Python => "Python",
            Self::Perl => "Perl",
            Self::Go => "Go",
            Self::Zig => "Zig",
            Self::Odin => "Odin",
            Self::JavaScript => "JavaScript",
            Self::TypeScript => "TypeScript",
            Self::Lua => "Lua",
            Self::Java => "Java",
            Self::CSharp => "C#",
            Self::Ruby => "Ruby",
            Self::Php => "PHP",
            Self::Swift => "Swift",
            Self::Kotlin => "Kotlin",
            Self::Bash => "Bash",
            Self::Sql => "SQL",
            Self::Dart => "Dart",
            Self::Scala => "Scala",
            Self::Haskell => "Haskell",
            Self::OCaml => "OCaml",
            Self::Gleam => "Gleam",
            Self::D => "D",
            Self::Nim => "Nim",
            Self::Fortran => "Fortran",
            Self::Elixir => "Elixir",
            Self::Erlang => "Erlang",
            Self::Julia => "Julia",
            Self::R => "R",
            Self::Matlab => "MATLAB",
            Self::Solidity => "Solidity",
            Self::FSharp => "F#",
            Self::Mojo => "Mojo",
            Self::Verilog => "Verilog",
            Self::Cuda => "CUDA",
            Self::Wgsl => "WGSL",
            Self::Ada => "Ada",
            Self::Groovy => "Groovy",
            Self::Clojure => "Clojure",
            Self::Assembly => "Assembly",
            Self::Tcl => "Tcl",
            Self::Scheme => "Scheme",
            Self::Json => "JSON",
            Self::Toml => "TOML",
            Self::Yaml => "YAML",
            Self::Dockerfile => "Dockerfile",
            Self::Makefile => "Makefile",
            Self::CMake => "CMake",
            Self::Glsl => "GLSL",
            Self::Hlsl => "HLSL",
            Self::ObjectiveC => "Objective-C",
            Self::V => "V",
            Self::CommonLisp => "Common Lisp",
            Self::Pascal => "Pascal",
            Self::PowerShell => "PowerShell",
            Self::Fish => "Fish",
            Self::Awk => "AWK",
            Self::Hare => "Hare",
            Self::Html => "HTML",
            Self::Xml => "XML",
            Self::Css => "CSS",
            Self::Graphql => "GraphQL",
            Self::Protobuf => "Protobuf",
            Self::Cobol => "COBOL",
            Self::Vhdl => "VHDL",
            Self::CHeader => "C Header",
            Self::CppHeader => "C++ Header",
            Self::Sass => "Sass",
            Self::Nix => "Nix",
            Self::Hcl => "HCL",
            Self::Llvm => "LLVM",
            Self::Wat => "WebAssembly",
            Self::Tex => "TeX",
            Self::Elm => "Elm",
            Self::PureScript => "PureScript",
            Self::Racket => "Racket",
            Self::Sml => "Standard ML",
            Self::SystemVerilog => "SystemVerilog",
            Self::Meson => "Meson",
            Self::Starlark => "Starlark",
            Self::Justfile => "Justfile",
            Self::Svelte => "Svelte",
            Self::Vue => "Vue",
            Self::Astro => "Astro",
            Self::ObjectiveCpp => "Objective-C++",
            Self::ActionScript => "ActionScript",
            Self::Apex => "Apex",
            Self::AutoHotkey => "AutoHotkey",
            Self::Crystal => "Crystal",
            Self::Vala => "Vala",
            Self::Chapel => "Chapel",
            Self::Pony => "Pony",
            Self::Ballerina => "Ballerina",
            Self::CoffeeScript => "CoffeeScript",
            Self::Less => "Less",
            Self::VimScript => "Vim Script",
            Self::Batch => "Batch",
            Self::Haxe => "Haxe",
            Self::Qml => "QML",
            Self::Ron => "RON",
            Self::Thrift => "Thrift",
            Self::Prisma => "Prisma",
            Self::Kdl => "KDL",
            Self::CapnProto => "Cap'n Proto",
            Self::Cue => "CUE",
            Self::Jsonnet => "Jsonnet",
            Self::Dhall => "Dhall",
            Self::Nickel => "Nickel",
            Self::Bicep => "Bicep",
            Self::Wit => "WIT",
            Self::Move => "Move",
            Self::Cairo => "Cairo",
            Self::Vyper => "Vyper",
            Self::Fennel => "Fennel",
            Self::Hy => "Hy",
            Self::EmacsLisp => "Emacs Lisp",
            Self::Raku => "Raku",
            Self::Forth => "Forth",
            Self::Smalltalk => "Smalltalk",
            Self::Wren => "Wren",
            Self::FlatBuffers => "FlatBuffers",
            Self::Smithy => "Smithy",
            Self::Janet => "Janet",
            Self::Idris => "Idris",
            Self::Modelica => "Modelica",
            Self::Stan => "Stan",
            Self::Shen => "Shen",
            Self::Firrtl => "FIRRTL",
            Self::Abap => "ABAP",
            Self::Stata => "Stata",
            Self::GDScript => "GDScript",
            Self::Prolog => "Prolog",
            Self::Agda => "Agda",
            Self::OpenCL => "OpenCL",
            Self::PostScript => "PostScript",
            Self::Grain => "Grain",
            Self::Prql => "PRQL",
            Self::Q => "Q",
            Self::Slang => "Slang",
            Self::AutoIt => "AutoIt",
            Self::Lean => "Lean",
            Self::Uiua => "Uiua",
            Self::Bqn => "BQN",
            Self::Cypher => "Cypher",
            Self::Gherkin => "Gherkin",
            Self::Eiffel => "Eiffel",
            Self::SuperCollider => "SuperCollider",
            Self::Red => "Red",
            Self::Koka => "Koka",
            Self::Bluespec => "Bluespec",
            Self::Modula2 => "Modula-2",
            Self::Rexx => "Rexx",
            Self::Rebol => "Rebol",
            Self::Factor => "Factor",
            Self::Logtalk => "Logtalk",
            Self::Sparql => "SPARQL",
            Self::Chuck => "ChucK",
            Self::Io => "Io",
            Self::Pike => "Pike",
            Self::Dylan => "Dylan",
            Self::OpenSCAD => "OpenSCAD",
            Self::P4 => "P4",
            Self::Alloy => "Alloy",
            Self::AppleScript => "AppleScript",
            Self::Carp => "Carp",
            Self::LiveScript => "LiveScript",
            Self::MoonScript => "MoonScript",
            Self::Modula3 => "Modula-3",
            Self::Oberon => "Oberon",
            Self::Clean => "Clean",
            Self::HolyC => "HolyC",
            Self::Clarity => "Clarity",
            Self::Pawn => "Pawn",
            Self::BlitzMax => "BlitzMax",
            Self::Asymptote => "Asymptote",
            Self::Gnuplot => "Gnuplot",
            Self::Processing => "Processing",
            Self::Mlir => "MLIR",
            Self::Txl => "TXL",
            Self::Pact => "Pact",
            Self::Arduino => "Arduino",
            Self::Vba => "VBA",
            Self::Ceylon => "Ceylon",
            Self::Fantom => "Fantom",
            Self::Xtend => "Xtend",
            Self::Abnf => "ABNF",
            Self::Al => "AL",
            Self::JLang => "J",
            Self::Spice => "Spice",
            Self::Ats => "ATS",
        }
    }

    #[inline(always)]
    pub const fn mask(self) -> LangMask {
        LangMask::from_lang(self)
    }

    #[inline(always)]
    pub const fn flag_aliases(self) -> &'static [&'static str] {
        match self {
            Self::C => &["-c", "--c"],
            Self::Cpp => &["-cpp", "--cpp", "-c++", "--c++"],
            Self::Rust => &["-rs", "--rs", "-rust", "--rust"],
            Self::Python => &["-py", "--py", "-python", "--python"],
            Self::Perl => &["-pl", "--pl", "-perl", "--perl"],
            Self::Go => &["-go", "--go", "-golang", "--golang"],
            Self::Zig => &["-zig", "--zig"],
            Self::Odin => &["-odin", "--odin"],
            Self::JavaScript => &["-js", "--js", "-javascript", "--javascript"],
            Self::TypeScript => &["-ts", "--ts", "-typescript", "--typescript"],
            Self::Lua => &["-lua", "--lua"],
            Self::Java => &["-java", "--java"],
            Self::CSharp => &["-cs", "--cs", "-csharp", "--csharp", "-c#", "--c#"],
            Self::Ruby => &["-rb", "--rb", "-ruby", "--ruby"],
            Self::Php => &["-php", "--php"],
            Self::Swift => &["-swift", "--swift"],
            Self::Kotlin => &["-kt", "--kt", "-kotlin", "--kotlin"],
            Self::Bash => &["-sh", "--sh", "-bash", "--bash"],
            Self::Sql => &["-sql", "--sql"],
            Self::Dart => &["-dart", "--dart"],
            Self::Scala => &["-scala", "--scala"],
            Self::Haskell => &["-hs", "--hs", "-haskell", "--haskell"],
            Self::OCaml => &["-ml", "--ml", "-ocaml", "--ocaml"],
            Self::Gleam => &["-gleam", "--gleam"],
            Self::D => &["-d", "--d"],
            Self::Nim => &["-nim", "--nim"],
            Self::Fortran => &["-f", "--f", "-fortran", "--fortran"],
            Self::Elixir => &["-ex", "--ex", "-elixir", "--elixir"],
            Self::Erlang => &["-erl", "--erl", "-erlang", "--erlang"],
            Self::Julia => &["-jl", "--jl", "-julia", "--julia"],
            Self::R => &["-r", "--r"],
            Self::Matlab => &["-m", "--m", "-matlab", "--matlab", "-octave", "--octave"],
            Self::Solidity => &["-sol", "--sol", "-solidity", "--solidity"],
            Self::FSharp => &["-fs", "--fs", "-fsharp", "--fsharp", "-f#", "--f#"],
            Self::Mojo => &["-mojo", "--mojo"],
            Self::Verilog => &["-v", "--v", "-verilog", "--verilog"],
            Self::Cuda => &["-cu", "--cu", "-cuda", "--cuda"],
            Self::Wgsl => &["-wgsl", "--wgsl"],
            Self::Ada => &["-ada", "--ada"],
            Self::Groovy => &["-groovy", "--groovy", "-gvy", "--gvy"],
            Self::Clojure => &["-clj", "--clj", "-clojure", "--clojure"],
            Self::Assembly => &["-asm", "--asm", "-s", "--s", "-assembly", "--assembly"],
            Self::Tcl => &["-tcl", "--tcl"],
            Self::Scheme => &["-scm", "--scm", "-scheme", "--scheme"],
            Self::Json => &["-json", "--json-lang"],
            Self::Toml => &["-toml", "--toml"],
            Self::Yaml => &["-yaml", "--yaml", "-yml", "--yml"],
            Self::Dockerfile => &["-docker", "--docker", "-dockerfile", "--dockerfile"],
            Self::Makefile => &["-make", "--make", "-makefile", "--makefile"],
            Self::CMake => &["-cmake", "--cmake"],
            Self::Glsl => &["-glsl", "--glsl"],
            Self::Hlsl => &["-hlsl", "--hlsl"],
            Self::ObjectiveC => &["-objc", "--objc"],
            Self::V => &["-vlang", "--vlang"],
            Self::CommonLisp => &["-lisp", "--lisp", "-clisp", "--clisp", "-common-lisp", "--common-lisp"],
            Self::Pascal => &["-pas", "--pas", "-pascal", "--pascal"],
            Self::PowerShell => &["-ps1", "--ps1", "-powershell", "--powershell", "-pwsh", "--pwsh"],
            Self::Fish => &["-fish", "--fish"],
            Self::Awk => &["-awk", "--awk"],
            Self::Hare => &["-ha", "--ha", "-hare", "--hare"],
            Self::Html => &["-html", "--html", "-htm", "--htm"],
            Self::Xml => &["-xml", "--xml"],
            Self::Css => &["-css", "--css"],
            Self::Graphql => &["-graphql", "--graphql", "-gql", "--gql"],
            Self::Protobuf => &["-proto", "--proto", "-protobuf", "--protobuf"],
            Self::Cobol => &["-cobol", "--cobol", "-cbl", "--cbl"],
            Self::Vhdl => &["-vhdl", "--vhdl", "-vhd", "--vhd"],
            Self::CHeader => &["-ch", "--ch", "-c-header", "--c-header"],
            Self::CppHeader => &["-cxxh", "--cxxh", "-cpp-header", "--cpp-header"],
            Self::Sass => &["-sass", "--sass", "-scss", "--scss"],
            Self::Nix => &["-nix", "--nix"],
            Self::Hcl => &["-hcl", "--hcl", "-tf", "--tf", "-terraform", "--terraform"],
            Self::Llvm => &["-llvm", "--llvm", "-ll", "--ll"],
            Self::Wat => &["-wat", "--wat", "-wast", "--wast", "-wasm-text", "--wasm-text"],
            Self::Tex => &["-tex", "--tex", "-latex", "--latex"],
            Self::Elm => &["-elm", "--elm"],
            Self::PureScript => &["-purs", "--purs", "-purescript", "--purescript"],
            Self::Racket => &["-rkt", "--rkt", "-racket", "--racket"],
            Self::Sml => &["-sml", "--sml"],
            Self::SystemVerilog => &["-sv", "--sv", "-systemverilog", "--systemverilog"],
            Self::Meson => &["-meson", "--meson"],
            Self::Starlark => &["-bzl", "--bzl", "-bazel", "--bazel", "-starlark", "--starlark"],
            Self::Justfile => &["-just", "--just", "-justfile", "--justfile"],
            Self::Svelte => &["-svelte", "--svelte"],
            Self::Vue => &["-vue", "--vue"],
            Self::Astro => &["-astro", "--astro"],
            Self::ObjectiveCpp => &["-objcpp", "--objcpp", "-objcxx", "--objcxx"],
            Self::ActionScript => &["-as", "--as", "-actionscript", "--actionscript"],
            Self::Apex => &["-apex", "--apex"],
            Self::AutoHotkey => &["-ahk", "--ahk", "-autohotkey", "--autohotkey"],
            Self::Crystal => &["-cr", "--cr", "-crystal", "--crystal"],
            Self::Vala => &["-vala", "--vala"],
            Self::Chapel => &["-chpl", "--chpl", "-chapel", "--chapel"],
            Self::Pony => &["-pony", "--pony"],
            Self::Ballerina => &["-bal", "--bal", "-ballerina", "--ballerina"],
            Self::CoffeeScript => &["-coffee", "--coffee", "-coffeescript", "--coffeescript"],
            Self::Less => &["-less", "--less"],
            Self::VimScript => &["-vim", "--vim", "-vimscript", "--vimscript"],
            Self::Batch => &["-bat", "--bat", "-batch", "--batch", "-cmd", "--cmd"],
            Self::Haxe => &["-hx", "--hx", "-haxe", "--haxe"],
            Self::Qml => &["-qml", "--qml"],
            Self::Ron => &["-ron", "--ron"],
            Self::Thrift => &["-thrift", "--thrift"],
            Self::Prisma => &["-prisma", "--prisma"],
            Self::Kdl => &["-kdl", "--kdl"],
            Self::CapnProto => &["-capnp", "--capnp"],
            Self::Cue => &["-cue", "--cue"],
            Self::Jsonnet => &["-jsonnet", "--jsonnet"],
            Self::Dhall => &["-dhall", "--dhall"],
            Self::Nickel => &["-nickel", "--nickel", "-ncl", "--ncl"],
            Self::Bicep => &["-bicep", "--bicep"],
            Self::Wit => &["-wit", "--wit"],
            Self::Move => &["-move", "--move"],
            Self::Cairo => &["-cairo", "--cairo"],
            Self::Vyper => &["-vyper", "--vyper", "-vy", "--vy"],
            Self::Fennel => &["-fennel", "--fennel", "-fnl", "--fnl"],
            Self::Hy => &["-hy", "--hy"],
            Self::EmacsLisp => &["-elisp", "--elisp", "-el", "--el"],
            Self::Raku => &["-raku", "--raku"],
            Self::Forth => &["-forth", "--forth", "-fth", "--fth"],
            Self::Smalltalk => &["-smalltalk", "--smalltalk", "-st", "--st"],
            Self::Wren => &["-wren", "--wren"],
            Self::FlatBuffers => &["-flatbuffers", "--flatbuffers", "-fbs", "--fbs"],
            Self::Smithy => &["-smithy", "--smithy"],
            Self::Janet => &["-janet", "--janet"],
            Self::Idris => &["-idris", "--idris", "-idr", "--idr"],
            Self::Modelica => &["-modelica", "--modelica", "-mo", "--mo"],
            Self::Stan => &["-stan", "--stan"],
            Self::Shen => &["-shen", "--shen"],
            Self::Firrtl => &["-firrtl", "--firrtl", "-fir", "--fir"],
            Self::Abap => &["-abap", "--abap"],
            Self::Stata => &["-stata", "--stata", "-do", "--do"],
            Self::GDScript => &["-gdscript", "--gdscript", "-gd", "--gd"],
            Self::Prolog => &["-prolog", "--prolog", "-pro", "--pro"],
            Self::Agda => &["-agda", "--agda"],
            Self::OpenCL => &["-opencl", "--opencl", "-cl", "--cl"],
            Self::PostScript => &["-postscript", "--postscript", "-ps", "--ps"],
            Self::Grain => &["-grain", "--grain", "-gr", "--gr"],
            Self::Prql => &["-prql", "--prql"],
            Self::Q => &["-q", "--q", "-kdb", "--kdb"],
            Self::Slang => &["-slang", "--slang"],
            Self::AutoIt => &["-autoit", "--autoit", "-au3", "--au3"],
            Self::Lean => &["-lean", "--lean"],
            Self::Uiua => &["-uiua", "--uiua", "-ua", "--ua"],
            Self::Bqn => &["-bqn", "--bqn"],
            Self::Cypher => &["-cypher", "--cypher", "-cyp", "--cyp"],
            Self::Gherkin => &["-gherkin", "--gherkin", "-feature", "--feature"],
            Self::Eiffel => &["-eiffel", "--eiffel", "-e", "--e"],
            Self::SuperCollider => &["-scd", "--scd", "-supercollider", "--supercollider"],
            Self::Red => &["-red", "--red"],
            Self::Koka => &["-koka", "--koka", "-kk", "--kk"],
            Self::Bluespec => &["-bsv", "--bsv", "-bluespec", "--bluespec"],
            Self::Modula2 => &["-m2", "--m2", "-modula2", "--modula2"],
            Self::Rexx => &["-rexx", "--rexx", "-rex", "--rex"],
            Self::Rebol => &["-rebol", "--rebol", "-reb", "--reb"],
            Self::Factor => &["-factor", "--factor"],
            Self::Logtalk => &["-logtalk", "--logtalk", "-lgt", "--lgt"],
            Self::Sparql => &["-sparql", "--sparql", "-rq", "--rq"],
            Self::Chuck => &["-chuck", "--chuck", "-ck", "--ck"],
            Self::Io => &["-io", "--io"],
            Self::Pike => &["-pike", "--pike"],
            Self::Dylan => &["-dylan", "--dylan", "-dyl", "--dyl"],
            Self::OpenSCAD => &["-scad", "--scad", "-openscad", "--openscad"],
            Self::P4 => &["-p4", "--p4"],
            Self::Alloy => &["-als", "--als", "-alloy", "--alloy"],
            Self::AppleScript => &["-applescript", "--applescript", "-scpt", "--scpt"],
            Self::Carp => &["-carp", "--carp"],
            Self::LiveScript => &["-ls", "--ls", "-livescript", "--livescript"],
            Self::MoonScript => &["-moon", "--moon", "-moonscript", "--moonscript"],
            Self::Modula3 => &["-m3", "--m3", "-modula3", "--modula3"],
            Self::Oberon => &["-obn", "--obn", "-oberon", "--oberon"],
            Self::Clean => &["-clean", "--clean", "-icl", "--icl"],
            Self::HolyC => &["-holyc", "--holyc", "-hc", "--hc"],
            Self::Clarity => &["-clarity", "--clarity", "-clar", "--clar"],
            Self::Pawn => &["-pawn", "--pawn", "-pwn", "--pwn"],
            Self::BlitzMax => &["-blitzmax", "--blitzmax", "-bmx", "--bmx", "-bb", "--bb"],
            Self::Asymptote => &["-asymptote", "--asymptote", "-asy", "--asy"],
            Self::Gnuplot => &["-gnuplot", "--gnuplot", "-gp", "--gp"],
            Self::Processing => &["-processing", "--processing", "-pde", "--pde"],
            Self::Mlir => &["-mlir", "--mlir"],
            Self::Txl => &["-txl", "--txl"],
            Self::Pact => &["-pact", "--pact"],
            Self::Arduino => &["-arduino", "--arduino", "-ino", "--ino"],
            Self::Vba => &["-vba", "--vba", "-bas", "--bas"],
            Self::Ceylon => &["-ceylon", "--ceylon"],
            Self::Fantom => &["-fantom", "--fantom", "-fan", "--fan"],
            Self::Xtend => &["-xtend", "--xtend"],
            Self::Abnf => &["-abnf", "--abnf"],
            Self::Al => &["-al", "--al"],
            Self::JLang => &["-j", "--j", "-jlang", "--jlang", "-ijs", "--ijs"],
            Self::Spice => &["-spice", "--spice", "-cir", "--cir", "-sp", "--sp"],
            Self::Ats => &["-ats", "--ats", "-dats", "--dats"],
        }
    }

    #[inline(always)]
    pub fn from_flag(arg: &[u8]) -> Option<Self> {
        match arg {
            b"-c" | b"--c" | b"-C" => Some(Self::C),
            b"-cpp" | b"--cpp" | b"-CPP" | b"--CPP" | b"-c++" | b"--c++" | b"-C++" | b"--C++" => {
                Some(Self::Cpp)
            }
            b"-rs" | b"--rs" | b"-RS" | b"--RS" | b"-rust" | b"--rust" | b"-RUST" | b"--RUST" => {
                Some(Self::Rust)
            }
            b"-py" | b"--py" | b"-PY" | b"--PY" | b"-python" | b"--python" | b"-PYTHON"
            | b"--PYTHON" => Some(Self::Python),
            b"-pl" | b"--pl" | b"-PL" | b"--PL" | b"-perl" | b"--perl" | b"-PERL" | b"--PERL" => {
                Some(Self::Perl)
            }
            b"-go" | b"--go" | b"-GO" | b"--GO" | b"-golang" | b"--golang" | b"-GOLANG"
            | b"--GOLANG" => Some(Self::Go),
            b"-zig" | b"--zig" | b"-ZIG" | b"--ZIG" => Some(Self::Zig),
            b"-odin" | b"--odin" | b"-ODIN" | b"--ODIN" => Some(Self::Odin),
            b"-js" | b"--js" | b"-JS" | b"--JS" | b"-javascript" | b"--javascript"
            | b"-JAVASCRIPT" | b"--JAVASCRIPT" => Some(Self::JavaScript),
            b"-ts" | b"--ts" | b"-TS" | b"--TS" | b"-typescript" | b"--typescript"
            | b"-TYPESCRIPT" | b"--TYPESCRIPT" => Some(Self::TypeScript),
            b"-lua" | b"--lua" | b"-LUA" | b"--LUA" => Some(Self::Lua),
            b"-java" | b"--java" | b"-JAVA" | b"--JAVA" => Some(Self::Java),
            b"-cs" | b"--cs" | b"-CS" | b"--CS" | b"-csharp" | b"--csharp" | b"-CSHARP"
            | b"--CSHARP" | b"-c#" | b"--c#" | b"-C#" | b"--C#" => Some(Self::CSharp),
            b"-rb" | b"--rb" | b"-RB" | b"--RB" | b"-ruby" | b"--ruby" | b"-RUBY" | b"--RUBY" => {
                Some(Self::Ruby)
            }
            b"-php" | b"--php" | b"-PHP" | b"--PHP" => Some(Self::Php),
            b"-swift" | b"--swift" | b"-SWIFT" | b"--SWIFT" => Some(Self::Swift),
            b"-kt" | b"--kt" | b"-KT" | b"--KT" | b"-kotlin" | b"--kotlin" | b"-KOTLIN"
            | b"--KOTLIN" => Some(Self::Kotlin),
            b"-sh" | b"--sh" | b"-SH" | b"--SH" | b"-bash" | b"--bash" | b"-BASH" | b"--BASH" => {
                Some(Self::Bash)
            }
            b"-sql" | b"--sql" | b"-SQL" | b"--SQL" => Some(Self::Sql),
            b"-dart" | b"--dart" | b"-DART" | b"--DART" => Some(Self::Dart),
            b"-scala" | b"--scala" | b"-SCALA" | b"--SCALA" => Some(Self::Scala),
            b"-hs" | b"--hs" | b"-HS" | b"--HS" | b"-haskell" | b"--haskell" | b"-HASKELL"
            | b"--HASKELL" => Some(Self::Haskell),
            b"-ml" | b"--ml" | b"-ML" | b"--ML" | b"-ocaml" | b"--ocaml" | b"-OCAML"
            | b"--OCAML" => Some(Self::OCaml),
            b"-gleam" | b"--gleam" | b"-GLEAM" | b"--GLEAM" => Some(Self::Gleam),
            b"-d" | b"--d" | b"-D" => Some(Self::D),
            b"-nim" | b"--nim" | b"-NIM" | b"--NIM" => Some(Self::Nim),
            b"-f" | b"--f" | b"-F" | b"--F" | b"-fortran" | b"--fortran" | b"-FORTRAN"
            | b"--FORTRAN" => Some(Self::Fortran),
            b"-ex" | b"--ex" | b"-EX" | b"--EX" | b"-elixir" | b"--elixir" | b"-ELIXIR"
            | b"--ELIXIR" => Some(Self::Elixir),
            b"-erl" | b"--erl" | b"-ERL" | b"--ERL" | b"-erlang" | b"--erlang" | b"-ERLANG"
            | b"--ERLANG" => Some(Self::Erlang),
            b"-jl" | b"--jl" | b"-JL" | b"--JL" | b"-julia" | b"--julia" | b"-JULIA"
            | b"--JULIA" => Some(Self::Julia),
            b"-r" | b"--r" | b"-R" | b"--R" => Some(Self::R),
            b"-m" | b"--m" | b"-M" | b"--M" | b"-matlab" | b"--matlab" | b"-MATLAB"
            | b"--MATLAB" | b"-octave" | b"--octave" | b"-OCTAVE" | b"--OCTAVE" => {
                Some(Self::Matlab)
            }
            b"-sol" | b"--sol" | b"-SOL" | b"--SOL" | b"-solidity" | b"--solidity" | b"-SOLIDITY" | b"--SOLIDITY" => {
                Some(Self::Solidity)
            }
            b"-fs" | b"--fs" | b"-FS" | b"--FS" | b"-fsharp" | b"--fsharp" | b"-FSHARP" | b"--FSHARP" | b"-f#" | b"--f#" | b"-F#" | b"--F#" => {
                Some(Self::FSharp)
            }
            b"-mojo" | b"--mojo" | b"-MOJO" | b"--MOJO" => {
                Some(Self::Mojo)
            }
            b"-v" | b"--v" | b"-V" | b"--V" | b"-verilog" | b"--verilog" | b"-VERILOG" | b"--VERILOG" => {
                Some(Self::Verilog)
            }
            b"-cu" | b"--cu" | b"-CU" | b"--CU" | b"-cuda" | b"--cuda" | b"-CUDA" | b"--CUDA" => {
                Some(Self::Cuda)
            }
            b"-wgsl" | b"--wgsl" | b"-WGSL" | b"--WGSL" => {
                Some(Self::Wgsl)
            }
            b"-ada" | b"--ada" | b"-ADA" | b"--ADA" => {
                Some(Self::Ada)
            }
            b"-groovy" | b"--groovy" | b"-GROOVY" | b"--GROOVY" | b"-gvy" | b"--gvy" | b"-GVY" | b"--GVY" => {
                Some(Self::Groovy)
            }
            b"-clj" | b"--clj" | b"-CLJ" | b"--CLJ" | b"-clojure" | b"--clojure" | b"-CLOJURE" | b"--CLOJURE" => {
                Some(Self::Clojure)
            }
            b"-asm" | b"--asm" | b"-ASM" | b"--ASM" | b"-s" | b"--s" | b"-assembly" | b"--assembly" => {
                Some(Self::Assembly)
            }
            b"-tcl" | b"--tcl" | b"-TCL" | b"--TCL" => {
                Some(Self::Tcl)
            }
            b"-scm" | b"--scm" | b"-SCM" | b"--SCM" | b"-scheme" | b"--scheme" => {
                Some(Self::Scheme)
            }
            b"-json" | b"--json-lang" => {
                Some(Self::Json)
            }
            b"-toml" | b"--toml" | b"-TOML" | b"--TOML" => {
                Some(Self::Toml)
            }
            b"-yaml" | b"--yaml" | b"-YAML" | b"--YAML" | b"-yml" | b"--yml" | b"-YML" | b"--YML" => {
                Some(Self::Yaml)
            }
            b"-docker" | b"--docker" | b"-DOCKER" | b"--DOCKER" | b"-dockerfile" | b"--dockerfile" | b"-DOCKERFILE" | b"--DOCKERFILE" => {
                Some(Self::Dockerfile)
            }
            b"-make" | b"--make" | b"-MAKE" | b"--MAKE" | b"-makefile" | b"--makefile" | b"-MAKEFILE" | b"--MAKEFILE" => {
                Some(Self::Makefile)
            }
            b"-cmake" | b"--cmake" | b"-CMAKE" | b"--CMAKE" => {
                Some(Self::CMake)
            }
            b"-glsl" | b"--glsl" | b"-GLSL" | b"--GLSL" => {
                Some(Self::Glsl)
            }
            b"-hlsl" | b"--hlsl" | b"-HLSL" | b"--HLSL" => {
                Some(Self::Hlsl)
            }
            b"-objc" | b"--objc" | b"-OBJC" | b"--OBJC" | b"-objective-c" | b"--objective-c" | b"-OBJECTIVE-C" | b"--OBJECTIVE-C" => {
                Some(Self::ObjectiveC)
            }
            b"-vlang" | b"--vlang" | b"-VLANG" | b"--VLANG" => {
                Some(Self::V)
            }
            b"-lisp" | b"--lisp" | b"-clisp" | b"--clisp" | b"-LISP" | b"--LISP" | b"-CLISP" | b"--CLISP" | b"-common-lisp" | b"--common-lisp" => {
                Some(Self::CommonLisp)
            }
            b"-pas" | b"--pas" | b"-PAS" | b"--PAS" | b"-pascal" | b"--pascal" | b"-PASCAL" | b"--PASCAL" => {
                Some(Self::Pascal)
            }
            b"-ps1" | b"--ps1" | b"-PS1" | b"--PS1" | b"-powershell" | b"--powershell" | b"-POWERSHELL" | b"--POWERSHELL" | b"-pwsh" | b"--pwsh" | b"-PWSH" | b"--PWSH" => {
                Some(Self::PowerShell)
            }
            b"-fish" | b"--fish" | b"-FISH" | b"--FISH" => {
                Some(Self::Fish)
            }
            b"-awk" | b"--awk" | b"-AWK" | b"--AWK" => {
                Some(Self::Awk)
            }
            b"-ha" | b"--ha" | b"-HA" | b"--HA" | b"-hare" | b"--hare" | b"-HARE" | b"--HARE" => {
                Some(Self::Hare)
            }
            b"-html" | b"--html" | b"-HTML" | b"--HTML" | b"-htm" | b"--htm" | b"-HTM" | b"--HTM" => {
                Some(Self::Html)
            }
            b"-xml" | b"--xml" | b"-XML" | b"--XML" => {
                Some(Self::Xml)
            }
            b"-css" | b"--css" | b"-CSS" | b"--CSS" => {
                Some(Self::Css)
            }
            b"-sass" | b"--sass" | b"-SASS" | b"--SASS" | b"-scss" | b"--scss" | b"-SCSS" | b"--SCSS" => {
                Some(Self::Sass)
            }
            b"-nix" | b"--nix" | b"-NIX" | b"--NIX" => {
                Some(Self::Nix)
            }
            b"-hcl" | b"--hcl" | b"-HCL" | b"--HCL" | b"-tf" | b"--tf" | b"-TF" | b"--TF" | b"-terraform" | b"--terraform" | b"-TERRAFORM" | b"--TERRAFORM" => {
                Some(Self::Hcl)
            }
            b"-llvm" | b"--llvm" | b"-LLVM" | b"--LLVM" | b"-ll" | b"--ll" | b"-LL" | b"--LL" => {
                Some(Self::Llvm)
            }
            b"-wat" | b"--wat" | b"-WAT" | b"--WAT" | b"-wast" | b"--wast" | b"-WAST" | b"--WAST" | b"-wasm-text" | b"--wasm-text" => {
                Some(Self::Wat)
            }
            b"-tex" | b"--tex" | b"-TEX" | b"--TEX" | b"-latex" | b"--latex" | b"-LATEX" | b"--LATEX" => {
                Some(Self::Tex)
            }
            b"-graphql" | b"--graphql" | b"-GRAPHQL" | b"--GRAPHQL" | b"-gql" | b"--gql" | b"-GQL" | b"--GQL" => {
                Some(Self::Graphql)
            }
            b"-proto" | b"--proto" | b"-PROTO" | b"--PROTO" | b"-protobuf" | b"--protobuf" | b"-PROTOBUF" | b"--PROTOBUF" => {
                Some(Self::Protobuf)
            }
            b"-cobol" | b"--cobol" | b"-COBOL" | b"--COBOL" | b"-cbl" | b"--cbl" | b"-CBL" | b"--CBL" => {
                Some(Self::Cobol)
            }
            b"-vhdl" | b"--vhdl" | b"-VHDL" | b"--VHDL" | b"-vhd" | b"--vhd" | b"-VHD" | b"--VHD" => {
                Some(Self::Vhdl)
            }
            b"-ch" | b"--ch" | b"-CH" | b"--CH" | b"-c-header" | b"--c-header" | b"-C-HEADER" | b"--C-HEADER" => {
                Some(Self::CHeader)
            }
            b"-cxxh" | b"--cxxh" | b"-CXXH" | b"--CXXH" | b"-cpp-header" | b"--cpp-header" | b"-CPP-HEADER" | b"--CPP-HEADER" => {
                Some(Self::CppHeader)
            }
            b"-elm" | b"--elm" | b"-ELM" | b"--ELM" => Some(Self::Elm),
            b"-purs" | b"--purs" | b"-PURS" | b"--PURS" | b"-purescript" | b"--purescript" | b"-PURESCRIPT" | b"--PURESCRIPT" => Some(Self::PureScript),
            b"-rkt" | b"--rkt" | b"-RKT" | b"--RKT" | b"-racket" | b"--racket" | b"-RACKET" | b"--RACKET" => Some(Self::Racket),
            b"-sml" | b"--sml" | b"-SML" | b"--SML" => Some(Self::Sml),
            b"-sv" | b"--sv" | b"-SV" | b"--SV" | b"-systemverilog" | b"--systemverilog" | b"-SYSTEMVERILOG" | b"--SYSTEMVERILOG" => Some(Self::SystemVerilog),
            b"-meson" | b"--meson" | b"-MESON" | b"--MESON" => Some(Self::Meson),
            b"-bzl" | b"--bzl" | b"-BZL" | b"--BZL" | b"-bazel" | b"--bazel" | b"-BAZEL" | b"--BAZEL" | b"-starlark" | b"--starlark" | b"-STARLARK" | b"--STARLARK" => Some(Self::Starlark),
            b"-just" | b"--just" | b"-JUST" | b"--JUST" | b"-justfile" | b"--justfile" | b"-JUSTFILE" | b"--JUSTFILE" => Some(Self::Justfile),
            b"-svelte" | b"--svelte" | b"-SVELTE" | b"--SVELTE" => Some(Self::Svelte),
            b"-vue" | b"--vue" | b"-VUE" | b"--VUE" => Some(Self::Vue),
            b"-astro" | b"--astro" | b"-ASTRO" | b"--ASTRO" => Some(Self::Astro),
            b"-objcpp" | b"--objcpp" | b"-OBJCPP" | b"--OBJCPP" | b"-objcxx" | b"--objcxx" | b"-OBJCXX" | b"--OBJCXX" => Some(Self::ObjectiveCpp),
            b"-as" | b"--as" | b"-AS" | b"--AS" | b"-actionscript" | b"--actionscript" | b"-ACTIONSCRIPT" | b"--ACTIONSCRIPT" => Some(Self::ActionScript),
            b"-apex" | b"--apex" | b"-APEX" | b"--APEX" => Some(Self::Apex),
            b"-ahk" | b"--ahk" | b"-AHK" | b"--AHK" | b"-autohotkey" | b"--autohotkey" | b"-AUTOHOTKEY" | b"--AUTOHOTKEY" => Some(Self::AutoHotkey),
            b"-cr" | b"--cr" | b"-CR" | b"--CR" | b"-crystal" | b"--crystal" | b"-CRYSTAL" | b"--CRYSTAL" => Some(Self::Crystal),
            b"-vala" | b"--vala" | b"-VALA" | b"--VALA" => Some(Self::Vala),
            b"-chpl" | b"--chpl" | b"-CHPL" | b"--CHPL" | b"-chapel" | b"--chapel" | b"-CHAPEL" | b"--CHAPEL" => Some(Self::Chapel),
            b"-pony" | b"--pony" | b"-PONY" | b"--PONY" => Some(Self::Pony),
            b"-bal" | b"--bal" | b"-BAL" | b"--BAL" | b"-ballerina" | b"--ballerina" | b"-BALLERINA" | b"--BALLERINA" => Some(Self::Ballerina),
            b"-coffee" | b"--coffee" | b"-COFFEE" | b"--COFFEE" | b"-coffeescript" | b"--coffeescript" | b"-COFFEESCRIPT" | b"--COFFEESCRIPT" => Some(Self::CoffeeScript),
            b"-less" | b"--less" | b"-LESS" | b"--LESS" => Some(Self::Less),
            b"-vim" | b"--vim" | b"-VIM" | b"--VIM" | b"-vimscript" | b"--vimscript" | b"-VIMSCRIPT" | b"--VIMSCRIPT" => Some(Self::VimScript),
            b"-bat" | b"--bat" | b"-BAT" | b"--BAT" | b"-batch" | b"--batch" | b"-BATCH" | b"--BATCH" | b"-cmd" | b"--cmd" | b"-CMD" | b"--CMD" => Some(Self::Batch),
            b"-hx" | b"--hx" | b"-HX" | b"--HX" | b"-haxe" | b"--haxe" | b"-HAXE" | b"--HAXE" => Some(Self::Haxe),
            b"-qml" | b"--qml" | b"-QML" | b"--QML" => Some(Self::Qml),
            b"-ron" | b"--ron" | b"-RON" | b"--RON" => Some(Self::Ron),
            b"-thrift" | b"--thrift" | b"-THRIFT" | b"--THRIFT" => Some(Self::Thrift),
            b"-prisma" | b"--prisma" | b"-PRISMA" | b"--PRISMA" => Some(Self::Prisma),
            b"-kdl" | b"--kdl" | b"-KDL" | b"--KDL" => Some(Self::Kdl),
            b"-capnp" | b"--capnp" | b"-CAPNP" | b"--CAPNP" => Some(Self::CapnProto),
            b"-cue" | b"--cue" | b"-CUE" | b"--CUE" => Some(Self::Cue),
            b"-jsonnet" | b"--jsonnet" | b"-JSONNET" | b"--JSONNET" => Some(Self::Jsonnet),
            b"-dhall" | b"--dhall" | b"-DHALL" | b"--DHALL" => Some(Self::Dhall),
            b"-nickel" | b"--nickel" | b"-NICKEL" | b"--NICKEL" | b"-ncl" | b"--ncl" | b"-NCL" | b"--NCL" => Some(Self::Nickel),
            b"-bicep" | b"--bicep" | b"-BICEP" | b"--BICEP" => Some(Self::Bicep),
            b"-wit" | b"--wit" | b"-WIT" | b"--WIT" => Some(Self::Wit),
            b"-move" | b"--move" | b"-MOVE" | b"--MOVE" => Some(Self::Move),
            b"-cairo" | b"--cairo" | b"-CAIRO" | b"--CAIRO" => Some(Self::Cairo),
            b"-vyper" | b"--vyper" | b"-VYPER" | b"--VYPER" | b"-vy" | b"--vy" | b"-VY" | b"--VY" => Some(Self::Vyper),
            b"-fennel" | b"--fennel" | b"-FENNEL" | b"--FENNEL" | b"-fnl" | b"--fnl" | b"-FNL" | b"--FNL" => Some(Self::Fennel),
            b"-hy" | b"--hy" | b"-HY" | b"--HY" => Some(Self::Hy),
            b"-elisp" | b"--elisp" | b"-ELISP" | b"--ELISP" | b"-el" | b"--el" | b"-EL" | b"--EL" => Some(Self::EmacsLisp),
            b"-raku" | b"--raku" | b"-RAKU" | b"--RAKU" => Some(Self::Raku),
            b"-forth" | b"--forth" | b"-FORTH" | b"--FORTH" | b"-fth" | b"--fth" | b"-FTH" | b"--FTH" => Some(Self::Forth),
            b"-smalltalk" | b"--smalltalk" | b"-SMALLTALK" | b"--SMALLTALK" | b"-st" | b"--st" | b"-ST" | b"--ST" => Some(Self::Smalltalk),
            b"-wren" | b"--wren" | b"-WREN" | b"--WREN" => Some(Self::Wren),
            b"-flatbuffers" | b"--flatbuffers" | b"-FLATBUFFERS" | b"--FLATBUFFERS" | b"-fbs" | b"--fbs" | b"-FBS" | b"--FBS" => Some(Self::FlatBuffers),
            b"-smithy" | b"--smithy" | b"-SMITHY" | b"--SMITHY" => Some(Self::Smithy),
            b"-janet" | b"--janet" | b"-JANET" | b"--JANET" => Some(Self::Janet),
            b"-idris" | b"--idris" | b"-IDRIS" | b"--IDRIS" | b"-idr" | b"--idr" | b"-IDR" | b"--IDR" => Some(Self::Idris),
            b"-modelica" | b"--modelica" | b"-MODELICA" | b"--MODELICA" | b"-mo" | b"--mo" | b"-MO" | b"--MO" => Some(Self::Modelica),
            b"-stan" | b"--stan" | b"-STAN" | b"--STAN" => Some(Self::Stan),
            b"-shen" | b"--shen" | b"-SHEN" | b"--SHEN" => Some(Self::Shen),
            b"-firrtl" | b"--firrtl" | b"-FIRRTL" | b"--FIRRTL" | b"-fir" | b"--fir" | b"-FIR" | b"--FIR" => Some(Self::Firrtl),
            b"-abap" | b"--abap" | b"-ABAP" | b"--ABAP" => Some(Self::Abap),
            b"-stata" | b"--stata" | b"-STATA" | b"--STATA" | b"-do" | b"--do" | b"-DO" | b"--DO" => Some(Self::Stata),
            b"-gdscript" | b"--gdscript" | b"-GDSCRIPT" | b"--GDSCRIPT" | b"-gd" | b"--gd" | b"-GD" | b"--GD" => Some(Self::GDScript),
            b"-prolog" | b"--prolog" | b"-PROLOG" | b"--PROLOG" | b"-pro" | b"--pro" | b"-PRO" | b"--PRO" => Some(Self::Prolog),
            b"-agda" | b"--agda" | b"-AGDA" | b"--AGDA" => Some(Self::Agda),
            b"-opencl" | b"--opencl" | b"-OPENCL" | b"--OPENCL" | b"-cl" | b"--cl" | b"-CL" | b"--CL" => Some(Self::OpenCL),
            b"-postscript" | b"--postscript" | b"-POSTSCRIPT" | b"--POSTSCRIPT" | b"-ps" | b"--ps" | b"-PS" | b"--PS" => Some(Self::PostScript),
            b"-grain" | b"--grain" | b"-GRAIN" | b"--GRAIN" | b"-gr" | b"--gr" | b"-GR" | b"--GR" => Some(Self::Grain),
            b"-prql" | b"--prql" | b"-PRQL" | b"--PRQL" => Some(Self::Prql),
            b"-q" | b"--q" | b"-Q" | b"--Q" | b"-kdb" | b"--kdb" | b"-KDB" | b"--KDB" => Some(Self::Q),
            b"-slang" | b"--slang" | b"-SLANG" | b"--SLANG" => Some(Self::Slang),
            b"-autoit" | b"--autoit" | b"-AUTOIT" | b"--AUTOIT" | b"-au3" | b"--au3" | b"-AU3" | b"--AU3" => Some(Self::AutoIt),
            b"-lean" | b"--lean" | b"-LEAN" | b"--LEAN" => Some(Self::Lean),
            b"-uiua" | b"--uiua" | b"-UIUA" | b"--UIUA" | b"-ua" | b"--ua" | b"-UA" | b"--UA" => Some(Self::Uiua),
            b"-bqn" | b"--bqn" | b"-BQN" | b"--BQN" => Some(Self::Bqn),
            b"-cypher" | b"--cypher" | b"-CYPHER" | b"--CYPHER" | b"-cyp" | b"--cyp" | b"-CYP" | b"--CYP" => Some(Self::Cypher),
            b"-gherkin" | b"--gherkin" | b"-GHERKIN" | b"--GHERKIN" | b"-feature" | b"--feature" | b"-FEATURE" | b"--FEATURE" => Some(Self::Gherkin),
            b"-eiffel" | b"--eiffel" | b"-EIFFEL" | b"--EIFFEL" | b"-e" | b"--e" | b"-E" | b"--E" => Some(Self::Eiffel),
            b"-scd" | b"--scd" | b"-SCD" | b"--SCD" | b"-supercollider" | b"--supercollider" | b"-SUPERCOLLIDER" | b"--SUPERCOLLIDER" => Some(Self::SuperCollider),
            b"-red" | b"--red" | b"-RED" | b"--RED" => Some(Self::Red),
            b"-koka" | b"--koka" | b"-KOKA" | b"--KOKA" | b"-kk" | b"--kk" | b"-KK" | b"--KK" => Some(Self::Koka),
            b"-bsv" | b"--bsv" | b"-BSV" | b"--BSV" | b"-bluespec" | b"--bluespec" | b"-BLUESPEC" | b"--BLUESPEC" => Some(Self::Bluespec),
            b"-m2" | b"--m2" | b"-M2" | b"--M2" | b"-modula2" | b"--modula2" | b"-MODULA2" | b"--MODULA2" => Some(Self::Modula2),
            b"-rexx" | b"--rexx" | b"-REXX" | b"--REXX" | b"-rex" | b"--rex" | b"-REX" | b"--REX" => Some(Self::Rexx),
            b"-rebol" | b"--rebol" | b"-REBOL" | b"--REBOL" | b"-reb" | b"--reb" | b"-REB" | b"--REB" => Some(Self::Rebol),
            b"-factor" | b"--factor" | b"-FACTOR" | b"--FACTOR" => Some(Self::Factor),
            b"-logtalk" | b"--logtalk" | b"-LOGTALK" | b"--LOGTALK" | b"-lgt" | b"--lgt" | b"-LGT" | b"--LGT" => Some(Self::Logtalk),
            b"-sparql" | b"--sparql" | b"-SPARQL" | b"--SPARQL" | b"-rq" | b"--rq" | b"-RQ" | b"--RQ" => Some(Self::Sparql),
            b"-chuck" | b"--chuck" | b"-CHUCK" | b"--CHUCK" | b"-ck" | b"--ck" | b"-CK" | b"--CK" => Some(Self::Chuck),
            b"-io" | b"--io" | b"-IO" | b"--IO" => Some(Self::Io),
            b"-pike" | b"--pike" | b"-PIKE" | b"--PIKE" => Some(Self::Pike),
            b"-dylan" | b"--dylan" | b"-DYLAN" | b"--DYLAN" | b"-dyl" | b"--dyl" | b"-DYL" | b"--DYL" => Some(Self::Dylan),
            b"-scad" | b"--scad" | b"-SCAD" | b"--SCAD" | b"-openscad" | b"--openscad" | b"-OPENSCAD" | b"--OPENSCAD" => Some(Self::OpenSCAD),
            b"-p4" | b"--p4" | b"-P4" | b"--P4" => Some(Self::P4),
            b"-als" | b"--als" | b"-ALS" | b"--ALS" | b"-alloy" | b"--alloy" | b"-ALLOY" | b"--ALLOY" => Some(Self::Alloy),
            b"-applescript" | b"--applescript" | b"-APPLESCRIPT" | b"--APPLESCRIPT" | b"-scpt" | b"--scpt" | b"-SCPT" | b"--SCPT" => Some(Self::AppleScript),
            b"-carp" | b"--carp" | b"-CARP" | b"--CARP" => Some(Self::Carp),
            b"-ls" | b"--ls" | b"-LS" | b"--LS" | b"-livescript" | b"--livescript" | b"-LIVESCRIPT" | b"--LIVESCRIPT" => Some(Self::LiveScript),
            b"-moon" | b"--moon" | b"-MOON" | b"--MOON" | b"-moonscript" | b"--moonscript" | b"-MOONSCRIPT" | b"--MOONSCRIPT" => Some(Self::MoonScript),
            b"-m3" | b"--m3" | b"-M3" | b"--M3" | b"-modula3" | b"--modula3" | b"-MODULA3" | b"--MODULA3" => Some(Self::Modula3),
            b"-obn" | b"--obn" | b"-OBN" | b"--OBN" | b"-oberon" | b"--oberon" | b"-OBERON" | b"--OBERON" => Some(Self::Oberon),
            b"-clean" | b"--clean" | b"-CLEAN" | b"--CLEAN" | b"-icl" | b"--icl" | b"-ICL" | b"--ICL" => Some(Self::Clean),
            b"-holyc" | b"--holyc" | b"-HOLYC" | b"--HOLYC" | b"-hc" | b"--hc" | b"-HC" | b"--HC" => Some(Self::HolyC),
            b"-clarity" | b"--clarity" | b"-CLARITY" | b"--CLARITY" | b"-clar" | b"--clar" | b"-CLAR" | b"--CLAR" => Some(Self::Clarity),
            b"-pawn" | b"--pawn" | b"-PAWN" | b"--PAWN" | b"-pwn" | b"--pwn" | b"-PWN" | b"--PWN" => Some(Self::Pawn),
            b"-blitzmax" | b"--blitzmax" | b"-BLITZMAX" | b"--BLITZMAX" | b"-bmx" | b"--bmx" | b"-BMX" | b"--BMX" | b"-bb" | b"--bb" | b"-BB" | b"--BB" => Some(Self::BlitzMax),
            b"-asymptote" | b"--asymptote" | b"-ASYMPTOTE" | b"--ASYMPTOTE" | b"-asy" | b"--asy" | b"-ASY" | b"--ASY" => Some(Self::Asymptote),
            b"-gnuplot" | b"--gnuplot" | b"-GNUPLOT" | b"--GNUPLOT" | b"-gp" | b"--gp" | b"-GP" | b"--GP" => Some(Self::Gnuplot),
            b"-processing" | b"--processing" | b"-PROCESSING" | b"--PROCESSING" | b"-pde" | b"--pde" | b"-PDE" | b"--PDE" => Some(Self::Processing),
            b"-mlir" | b"--mlir" | b"-MLIR" | b"--MLIR" => Some(Self::Mlir),
            b"-txl" | b"--txl" | b"-TXL" | b"--TXL" => Some(Self::Txl),
            b"-pact" | b"--pact" | b"-PACT" | b"--PACT" => Some(Self::Pact),
            b"-arduino" | b"--arduino" | b"-ARDUINO" | b"--ARDUINO" | b"-ino" | b"--ino" | b"-INO" | b"--INO" => Some(Self::Arduino),
            b"-vba" | b"--vba" | b"-VBA" | b"--VBA" | b"-bas" | b"--bas" | b"-BAS" | b"--BAS" => Some(Self::Vba),
            b"-ceylon" | b"--ceylon" | b"-CEYLON" | b"--CEYLON" => Some(Self::Ceylon),
            b"-fantom" | b"--fantom" | b"-FANTOM" | b"--FANTOM" | b"-fan" | b"--fan" | b"-FAN" | b"--FAN" => Some(Self::Fantom),
            b"-xtend" | b"--xtend" | b"-XTEND" | b"--XTEND" => Some(Self::Xtend),
            b"-abnf" | b"--abnf" | b"-ABNF" | b"--ABNF" => Some(Self::Abnf),
            b"-al" | b"--al" | b"-AL" | b"--AL" => Some(Self::Al),
            b"-j" | b"--j" | b"-J" | b"--J" | b"-jlang" | b"--jlang" | b"-JLANG" | b"--JLANG" | b"-ijs" | b"--ijs" | b"-IJS" | b"--IJS" => Some(Self::JLang),
            b"-spice" | b"--spice" | b"-SPICE" | b"--SPICE" | b"-cir" | b"--cir" | b"-CIR" | b"--CIR" | b"-sp" | b"--sp" | b"-SP" | b"--SP" => Some(Self::Spice),
            b"-ats" | b"--ats" | b"-ATS" | b"--ATS" | b"-dats" | b"--dats" | b"-DATS" | b"--DATS" => Some(Self::Ats),
            _ => None,
        }
    }
}

pub const MAX_TOTAL_KW_SLOTS: usize = 8192;

static SPECS: LazyLock<Box<[Spec; LANG_COUNT]>> = LazyLock::new(specs::build_all_specs);
static KW_META: LazyLock<([usize; LANG_COUNT], usize)> = LazyLock::new(|| {
    let mut offsets = [0usize; LANG_COUNT];
    let mut off = 0usize;
    for (i, kws) in specs::ALL_KEYWORD_NAMES.iter().enumerate() {
        offsets[i] = off;
        off += kws.len();
    }
    assert!(off <= MAX_TOTAL_KW_SLOTS);
    (offsets, off)
});

pub fn init_specs() {
    let _ = &*SPECS;
    let _ = &*KW_META;
}

#[derive(Clone, Copy)]
pub struct LangStats {
    lines: [i64; LANG_COUNT],
    code: [i64; LANG_COUNT],
    comments: [i64; LANG_COUNT],
    blanks: [i64; LANG_COUNT],
    keywords: [i64; LANG_COUNT],
    kw_counts: [i64; MAX_TOTAL_KW_SLOTS],
}

impl Default for LangStats {
    fn default() -> Self {
        Self {
            lines: [0; LANG_COUNT],
            code: [0; LANG_COUNT],
            comments: [0; LANG_COUNT],
            blanks: [0; LANG_COUNT],
            keywords: [0; LANG_COUNT],
            kw_counts: [0; MAX_TOTAL_KW_SLOTS],
        }
    }
}

impl LangStats {
    #[inline(always)]
    pub fn add(&mut self, other: &Self) {
        let (_, total_kw_slots) = *KW_META;
        for i in 0..LANG_COUNT {
            self.lines[i] += other.lines[i];
            self.code[i] += other.code[i];
            self.comments[i] += other.comments[i];
            self.blanks[i] += other.blanks[i];
            self.keywords[i] += other.keywords[i];
        }
        for k in 0..total_kw_slots {
            self.kw_counts[k] += other.kw_counts[k];
        }
    }

    #[inline(always)]
    pub fn lines(&self, lang: LangId) -> i64 {
        self.lines[lang as usize]
    }

    #[inline(always)]
    pub fn code_lines(&self, lang: LangId) -> i64 {
        self.code[lang as usize]
    }

    #[inline(always)]
    pub fn comment_lines(&self, lang: LangId) -> i64 {
        self.comments[lang as usize]
    }

    #[inline(always)]
    pub fn blank_lines(&self, lang: LangId) -> i64 {
        self.blanks[lang as usize]
    }

    #[inline(always)]
    pub fn total_keywords(&self, lang: LangId) -> i64 {
        self.keywords[lang as usize]
    }

    #[inline(always)]
    pub fn keyword_names(lang: LangId) -> &'static [&'static str] {
        specs::ALL_KEYWORD_NAMES[lang as usize]
    }

    #[inline(always)]
    pub fn keyword_counts(&self, lang: LangId) -> &[i64] {
        let idx = lang as usize;
        let (offsets, _) = &*KW_META;
        let off = offsets[idx];
        let cnt = specs::ALL_KEYWORD_NAMES[idx].len();
        &self.kw_counts[off..off + cnt]
    }

    #[cfg(test)]
    pub fn keyword_lens(lang: LangId) -> &'static [u8] {
        let idx = lang as usize;
        &SPECS[idx].kw_lens[..specs::ALL_KEYWORD_NAMES[idx].len()]
    }

    #[cfg(test)]
    pub fn kw_min_max(lang: LangId) -> (usize, usize) {
        let idx = lang as usize;
        (SPECS[idx].kw_min_len, SPECS[idx].kw_max_len)
    }

    #[cfg(test)]
    pub fn token_kind_and_lut(lang: LangId) -> (&'static [u8; 256], &'static [i8; 32]) {
        let idx = lang as usize;
        (&SPECS[idx].token_kind, &SPECS[idx].token_lut_lo)
    }

    #[cfg(test)]
    pub fn set_for_test(
        &mut self,
        lang: LangId,
        lines: i64,
        code: i64,
        comments: i64,
        blanks: i64,
        keywords: i64,
        first_kw: i64,
    ) {
        let idx = lang as usize;
        self.lines[idx] = lines;
        self.code[idx] = code;
        self.comments[idx] = comments;
        self.blanks[idx] = blanks;
        self.keywords[idx] = keywords;
        let (offsets, _) = &*KW_META;
        self.kw_counts[offsets[idx]] = first_kw;
    }
}

#[inline(always)]
fn has_stem(name: &[u8], dot_idx: usize) -> bool {
    dot_idx > 0 && name[dot_idx - 1] != b'/' && name[dot_idx - 1] != b'\\'
}

#[inline]
pub fn detect_language(name: &[u8], enabled_mask: LangMask) -> Option<LangId> {
    let name = get_basename(name);
    if enabled_mask.has(LangId::Makefile) && (name == b"Makefile" || name == b"makefile" || name == b"GNUmakefile") {
        return Some(LangId::Makefile);
    }
    if enabled_mask.has(LangId::Dockerfile) && (name == b"Dockerfile" || name == b"dockerfile" || name.starts_with(b"Dockerfile.") || name.starts_with(b"dockerfile.")) {
        return Some(LangId::Dockerfile);
    }
    if enabled_mask.has(LangId::CMake) && (name == b"CMakeLists.txt" || name == b"cmakelists.txt") {
        return Some(LangId::CMake);
    }
    if enabled_mask.has(LangId::Meson) && (name == b"meson.build" || name == b"meson_options.txt") {
        return Some(LangId::Meson);
    }
    if enabled_mask.has(LangId::Starlark) && (name == b"BUILD" || name == b"BUILD.bazel" || name == b"WORKSPACE" || name == b"WORKSPACE.bazel") {
        return Some(LangId::Starlark);
    }
    if enabled_mask.has(LangId::Justfile) && (name == b"justfile" || name == b"Justfile" || name == b".justfile") {
        return Some(LangId::Justfile);
    }
    let len = name.len();
    if len < 3 {
        return None;
    }
    if name[len - 2] == b'.' {
        if !has_stem(name, len - 2) {
            return None;
        }
        match name[len - 1] | 0x20 {
            b'c' if enabled_mask.has(LangId::C) => return Some(LangId::C),
            b'd' if enabled_mask.has(LangId::D) => return Some(LangId::D),
            b'f' if enabled_mask.has(LangId::Fortran) => return Some(LangId::Fortran),
            b'h' => {
                if enabled_mask.has(LangId::CHeader) {
                    return Some(LangId::CHeader);
                }
                if enabled_mask.has(LangId::CppHeader) {
                    return Some(LangId::CppHeader);
                }
            }
            b't' if enabled_mask.has(LangId::Perl) => return Some(LangId::Perl),
            b'r' if enabled_mask.has(LangId::R) => return Some(LangId::R),
            b'm' => {
                if enabled_mask.has(LangId::Matlab) {
                    return Some(LangId::Matlab);
                }
                if enabled_mask.has(LangId::ObjectiveC) {
                    return Some(LangId::ObjectiveC);
                }
            }
            b'v' => {
                if enabled_mask.has(LangId::Verilog) {
                    return Some(LangId::Verilog);
                }
                if enabled_mask.has(LangId::V) {
                    return Some(LangId::V);
                }
            }
            b's' if enabled_mask.has(LangId::Assembly) => return Some(LangId::Assembly),
            b'q' if enabled_mask.has(LangId::Q) => return Some(LangId::Q),
            b'p' if enabled_mask.has(LangId::Prolog) => return Some(LangId::Prolog),
            b'e' if enabled_mask.has(LangId::Eiffel) => return Some(LangId::Eiffel),
            _ => {}
        }
        return None;
    }
    if len >= 4 && name[len - 3] == b'.' {
        if !has_stem(name, len - 3) {
            return None;
        }
        let ext = [name[len - 2] | 0x20, name[len - 1] | 0x20];
        match &ext {
            b"rs" if enabled_mask.has(LangId::Rust) => return Some(LangId::Rust),
            b"hs" if enabled_mask.has(LangId::Haskell) => return Some(LangId::Haskell),
            b"cc" if enabled_mask.has(LangId::Cpp) => return Some(LangId::Cpp),
            b"hh" if enabled_mask.has(LangId::CppHeader) => return Some(LangId::CppHeader),
            b"py" if enabled_mask.has(LangId::Python) => return Some(LangId::Python),
            b"pl" | b"pm" if enabled_mask.has(LangId::Perl) => return Some(LangId::Perl),
            b"go" if enabled_mask.has(LangId::Go) => return Some(LangId::Go),
            b"js" if enabled_mask.has(LangId::JavaScript) => {
                return Some(LangId::JavaScript);
            }
            b"ts" if enabled_mask.has(LangId::TypeScript) => {
                return Some(LangId::TypeScript);
            }
            b"cs" if enabled_mask.has(LangId::CSharp) => return Some(LangId::CSharp),
            b"rb" if enabled_mask.has(LangId::Ruby) => return Some(LangId::Ruby),
            b"kt" if enabled_mask.has(LangId::Kotlin) => return Some(LangId::Kotlin),
            b"sh" if enabled_mask.has(LangId::Bash) => return Some(LangId::Bash),
            b"sc" if enabled_mask.has(LangId::Scala) => return Some(LangId::Scala),
            b"ml" if enabled_mask.has(LangId::OCaml) => return Some(LangId::OCaml),
            b"di" if enabled_mask.has(LangId::D) => return Some(LangId::D),
            b"ex" if enabled_mask.has(LangId::Elixir) => return Some(LangId::Elixir),
            b"jl" if enabled_mask.has(LangId::Julia) => return Some(LangId::Julia),
            b"fs" if enabled_mask.has(LangId::FSharp) => return Some(LangId::FSharp),
            b"vh" if enabled_mask.has(LangId::Verilog) => return Some(LangId::Verilog),
            b"sv" if enabled_mask.has(LangId::SystemVerilog) => return Some(LangId::SystemVerilog),
            b"cu" if enabled_mask.has(LangId::Cuda) => return Some(LangId::Cuda),
            b"ss" if enabled_mask.has(LangId::Scheme) => return Some(LangId::Scheme),
            b"mk" if enabled_mask.has(LangId::Makefile) => return Some(LangId::Makefile),
            b"mm" if enabled_mask.has(LangId::ObjectiveCpp) => return Some(LangId::ObjectiveCpp),
            b"ha" if enabled_mask.has(LangId::Hare) => return Some(LangId::Hare),
            b"cl" => {
                if enabled_mask.has(LangId::CommonLisp) {
                    return Some(LangId::CommonLisp);
                }
                if enabled_mask.has(LangId::OpenCL) {
                    return Some(LangId::OpenCL);
                }
            }
            b"pp" if enabled_mask.has(LangId::Pascal) => return Some(LangId::Pascal),
            b"tf" if enabled_mask.has(LangId::Hcl) => return Some(LangId::Hcl),
            b"ll" if enabled_mask.has(LangId::Llvm) => return Some(LangId::Llvm),
            b"as" if enabled_mask.has(LangId::ActionScript) => return Some(LangId::ActionScript),
            b"cr" if enabled_mask.has(LangId::Crystal) => return Some(LangId::Crystal),
            b"hx" if enabled_mask.has(LangId::Haxe) => return Some(LangId::Haxe),
            b"vy" if enabled_mask.has(LangId::Vyper) => return Some(LangId::Vyper),
            b"hy" if enabled_mask.has(LangId::Hy) => return Some(LangId::Hy),
            b"el" if enabled_mask.has(LangId::EmacsLisp) => return Some(LangId::EmacsLisp),
            b"st" if enabled_mask.has(LangId::Smalltalk) => return Some(LangId::Smalltalk),
            b"mo" if enabled_mask.has(LangId::Modelica) => return Some(LangId::Modelica),
            b"do" if enabled_mask.has(LangId::Stata) => return Some(LangId::Stata),
            b"gd" if enabled_mask.has(LangId::GDScript) => return Some(LangId::GDScript),
            b"ps" if enabled_mask.has(LangId::PostScript) => return Some(LangId::PostScript),
            b"gr" if enabled_mask.has(LangId::Grain) => return Some(LangId::Grain),
            b"ua" if enabled_mask.has(LangId::Uiua) => return Some(LangId::Uiua),
            b"kk" if enabled_mask.has(LangId::Koka) => return Some(LangId::Koka),
            b"m2" if enabled_mask.has(LangId::Modula2) => return Some(LangId::Modula2),
            b"rq" if enabled_mask.has(LangId::Sparql) => return Some(LangId::Sparql),
            b"ck" if enabled_mask.has(LangId::Chuck) => return Some(LangId::Chuck),
            b"io" if enabled_mask.has(LangId::Io) => return Some(LangId::Io),
            b"p4" if enabled_mask.has(LangId::P4) => return Some(LangId::P4),
            b"hc" if enabled_mask.has(LangId::HolyC) => return Some(LangId::HolyC),
            b"bb" if enabled_mask.has(LangId::BlitzMax) => return Some(LangId::BlitzMax),
            b"gp" if enabled_mask.has(LangId::Gnuplot) => return Some(LangId::Gnuplot),
            b"ls" if enabled_mask.has(LangId::LiveScript) => return Some(LangId::LiveScript),
            b"m3" | b"i3" if enabled_mask.has(LangId::Modula3) => return Some(LangId::Modula3),
            b"al" if enabled_mask.has(LangId::Al) => return Some(LangId::Al),
            b"sp" if enabled_mask.has(LangId::Spice) => return Some(LangId::Spice),
            _ => {}
        }
        return None;
    }
    if len >= 5 && name[len - 4] == b'.' {
        if !has_stem(name, len - 4) {
            return None;
        }
        let ext = [
            name[len - 3] | 0x20,
            name[len - 2] | 0x20,
            name[len - 1] | 0x20,
        ];
        match &ext {
            b"cpp" | b"cxx" | b"c++" if enabled_mask.has(LangId::Cpp) => {
                return Some(LangId::Cpp);
            }
            b"hpp" | b"hxx" | b"h++" | b"ipp" | b"inl" | b"ixx"
                if enabled_mask.has(LangId::CppHeader) =>
            {
                return Some(LangId::CppHeader);
            }
            b"pyi" | b"pyw" if enabled_mask.has(LangId::Python) => {
                return Some(LangId::Python);
            }
            b"lua" if enabled_mask.has(LangId::Lua) => return Some(LangId::Lua),
            b"lhs" if enabled_mask.has(LangId::Haskell) => return Some(LangId::Haskell),
            b"mli" if enabled_mask.has(LangId::OCaml) => return Some(LangId::OCaml),
            b"zig" | b"zon" if enabled_mask.has(LangId::Zig) => return Some(LangId::Zig),
            b"mjs" | b"cjs" | b"jsx" if enabled_mask.has(LangId::JavaScript) => {
                return Some(LangId::JavaScript);
            }
            b"mts" | b"cts" | b"tsx" if enabled_mask.has(LangId::TypeScript) => {
                return Some(LangId::TypeScript);
            }
            b"php" if enabled_mask.has(LangId::Php) => return Some(LangId::Php),
            b"kts" if enabled_mask.has(LangId::Kotlin) => return Some(LangId::Kotlin),
            b"sql" if enabled_mask.has(LangId::Sql) => return Some(LangId::Sql),
            b"nim" if enabled_mask.has(LangId::Nim) => return Some(LangId::Nim),
            b"for" | b"f90" | b"f95" | b"f03" | b"f08"
                if enabled_mask.has(LangId::Fortran) =>
            {
                return Some(LangId::Fortran);
            }
            b"exs" if enabled_mask.has(LangId::Elixir) => return Some(LangId::Elixir),
            b"erl" | b"hrl" if enabled_mask.has(LangId::Erlang) => {
                return Some(LangId::Erlang);
            }
            b"sol" if enabled_mask.has(LangId::Solidity) => return Some(LangId::Solidity),
            b"fsi" | b"fsx" if enabled_mask.has(LangId::FSharp) => return Some(LangId::FSharp),
            b"svh" if enabled_mask.has(LangId::SystemVerilog) => return Some(LangId::SystemVerilog),
            b"cuh" if enabled_mask.has(LangId::Cuda) => return Some(LangId::Cuda),
            b"adb" | b"ads" if enabled_mask.has(LangId::Ada) => return Some(LangId::Ada),
            b"gvy" if enabled_mask.has(LangId::Groovy) => return Some(LangId::Groovy),
            b"clj" | b"edn" if enabled_mask.has(LangId::Clojure) => return Some(LangId::Clojure),
            b"asm" if enabled_mask.has(LangId::Assembly) => return Some(LangId::Assembly),
            b"tcl" if enabled_mask.has(LangId::Tcl) => return Some(LangId::Tcl),
            b"scm" if enabled_mask.has(LangId::Scheme) => return Some(LangId::Scheme),
            b"rkt" if enabled_mask.has(LangId::Racket) => return Some(LangId::Racket),
            b"yml" if enabled_mask.has(LangId::Yaml) => return Some(LangId::Yaml),
            b"vsh" if enabled_mask.has(LangId::V) => return Some(LangId::V),
            b"lsp" if enabled_mask.has(LangId::CommonLisp) => return Some(LangId::CommonLisp),
            b"pas" if enabled_mask.has(LangId::Pascal) => return Some(LangId::Pascal),
            b"ps1" if enabled_mask.has(LangId::PowerShell) => return Some(LangId::PowerShell),
            b"awk" if enabled_mask.has(LangId::Awk) => return Some(LangId::Awk),
            b"htm" if enabled_mask.has(LangId::Html) => return Some(LangId::Html),
            b"xml" if enabled_mask.has(LangId::Xml) => return Some(LangId::Xml),
            b"css" if enabled_mask.has(LangId::Css) => return Some(LangId::Css),
            b"gql" if enabled_mask.has(LangId::Graphql) => return Some(LangId::Graphql),
            b"cbl" | b"cob" | b"cpy" if enabled_mask.has(LangId::Cobol) => return Some(LangId::Cobol),
            b"vhd" if enabled_mask.has(LangId::Vhdl) => return Some(LangId::Vhdl),
            b"nix" if enabled_mask.has(LangId::Nix) => return Some(LangId::Nix),
            b"hcl" if enabled_mask.has(LangId::Hcl) => return Some(LangId::Hcl),
            b"wat" if enabled_mask.has(LangId::Wat) => return Some(LangId::Wat),
            b"tex" | b"sty" if enabled_mask.has(LangId::Tex) => return Some(LangId::Tex),
            b"cls" => {
                if enabled_mask.has(LangId::Tex) {
                    return Some(LangId::Tex);
                }
                if enabled_mask.has(LangId::Apex) {
                    return Some(LangId::Apex);
                }
                if enabled_mask.has(LangId::Vba) {
                    return Some(LangId::Vba);
                }
            }
            b"elm" if enabled_mask.has(LangId::Elm) => return Some(LangId::Elm),
            b"sml" | b"sig" if enabled_mask.has(LangId::Sml) => return Some(LangId::Sml),
            b"bzl" if enabled_mask.has(LangId::Starlark) => return Some(LangId::Starlark),
            b"vue" if enabled_mask.has(LangId::Vue) => return Some(LangId::Vue),
            b"ahk" if enabled_mask.has(LangId::AutoHotkey) => return Some(LangId::AutoHotkey),
            b"bal" if enabled_mask.has(LangId::Ballerina) => return Some(LangId::Ballerina),
            b"vim" if enabled_mask.has(LangId::VimScript) => return Some(LangId::VimScript),
            b"bat" | b"cmd" if enabled_mask.has(LangId::Batch) => return Some(LangId::Batch),
            b"qml" if enabled_mask.has(LangId::Qml) => return Some(LangId::Qml),
            b"ron" if enabled_mask.has(LangId::Ron) => return Some(LangId::Ron),
            b"kdl" if enabled_mask.has(LangId::Kdl) => return Some(LangId::Kdl),
            b"cue" if enabled_mask.has(LangId::Cue) => return Some(LangId::Cue),
            b"ncl" if enabled_mask.has(LangId::Nickel) => return Some(LangId::Nickel),
            b"wit" if enabled_mask.has(LangId::Wit) => return Some(LangId::Wit),
            b"fnl" if enabled_mask.has(LangId::Fennel) => return Some(LangId::Fennel),
            b"fth" | b"4th" if enabled_mask.has(LangId::Forth) => return Some(LangId::Forth),
            b"fbs" if enabled_mask.has(LangId::FlatBuffers) => return Some(LangId::FlatBuffers),
            b"idr" if enabled_mask.has(LangId::Idris) => return Some(LangId::Idris),
            b"fir" if enabled_mask.has(LangId::Firrtl) => return Some(LangId::Firrtl),
            b"ado" if enabled_mask.has(LangId::Stata) => return Some(LangId::Stata),
            b"pro" if enabled_mask.has(LangId::Prolog) => return Some(LangId::Prolog),
            b"eps" if enabled_mask.has(LangId::PostScript) => return Some(LangId::PostScript),
            b"au3" if enabled_mask.has(LangId::AutoIt) => return Some(LangId::AutoIt),
            b"ocl" if enabled_mask.has(LangId::OpenCL) => return Some(LangId::OpenCL),
            b"bqn" if enabled_mask.has(LangId::Bqn) => return Some(LangId::Bqn),
            b"cyp" if enabled_mask.has(LangId::Cypher) => return Some(LangId::Cypher),
            b"scd" if enabled_mask.has(LangId::SuperCollider) => return Some(LangId::SuperCollider),
            b"red" if enabled_mask.has(LangId::Red) => return Some(LangId::Red),
            b"bsv" if enabled_mask.has(LangId::Bluespec) => return Some(LangId::Bluespec),
            b"mod" if enabled_mask.has(LangId::Modula2) => return Some(LangId::Modula2),
            b"rex" if enabled_mask.has(LangId::Rexx) => return Some(LangId::Rexx),
            b"reb" if enabled_mask.has(LangId::Rebol) => return Some(LangId::Rebol),
            b"lgt" if enabled_mask.has(LangId::Logtalk) => return Some(LangId::Logtalk),
            b"dyl" if enabled_mask.has(LangId::Dylan) => return Some(LangId::Dylan),
            b"als" if enabled_mask.has(LangId::Alloy) => return Some(LangId::Alloy),
            b"obn" if enabled_mask.has(LangId::Oberon) => return Some(LangId::Oberon),
            b"icl" | b"dcl" if enabled_mask.has(LangId::Clean) => return Some(LangId::Clean),
            b"pwn" if enabled_mask.has(LangId::Pawn) => return Some(LangId::Pawn),
            b"bmx" if enabled_mask.has(LangId::BlitzMax) => return Some(LangId::BlitzMax),
            b"asy" if enabled_mask.has(LangId::Asymptote) => return Some(LangId::Asymptote),
            b"pde" if enabled_mask.has(LangId::Processing) => return Some(LangId::Processing),
            b"txl" if enabled_mask.has(LangId::Txl) => return Some(LangId::Txl),
            b"ino" if enabled_mask.has(LangId::Arduino) => return Some(LangId::Arduino),
            b"vba" | b"bas" | b"frm" if enabled_mask.has(LangId::Vba) => return Some(LangId::Vba),
            b"fan" if enabled_mask.has(LangId::Fantom) => return Some(LangId::Fantom),
            b"cir" if enabled_mask.has(LangId::Spice) => return Some(LangId::Spice),
            b"ijs" if enabled_mask.has(LangId::JLang) => return Some(LangId::JLang),
            _ => {}
        }
        return None;
    }
    if len >= 6 && name[len - 5] == b'.' {
        if !has_stem(name, len - 5) {
            return None;
        }
        let ext = [
            name[len - 4] | 0x20,
            name[len - 3] | 0x20,
            name[len - 2] | 0x20,
            name[len - 1] | 0x20,
        ];
        match &ext {
            b"odin" if enabled_mask.has(LangId::Odin) => return Some(LangId::Odin),
            b"cppm" if enabled_mask.has(LangId::Cpp) => return Some(LangId::Cpp),
            b"java" if enabled_mask.has(LangId::Java) => return Some(LangId::Java),
            b"bash" if enabled_mask.has(LangId::Bash) => return Some(LangId::Bash),
            b"dart" if enabled_mask.has(LangId::Dart) => return Some(LangId::Dart),
            b"nims" if enabled_mask.has(LangId::Nim) => return Some(LangId::Nim),
            b"mojo" if enabled_mask.has(LangId::Mojo) => return Some(LangId::Mojo),
            b"wgsl" if enabled_mask.has(LangId::Wgsl) => return Some(LangId::Wgsl),
            b"cljs" | b"cljc" if enabled_mask.has(LangId::Clojure) => return Some(LangId::Clojure),
            b"json" if enabled_mask.has(LangId::Json) => return Some(LangId::Json),
            b"toml" if enabled_mask.has(LangId::Toml) => return Some(LangId::Toml),
            b"yaml" if enabled_mask.has(LangId::Yaml) => return Some(LangId::Yaml),
            b"glsl" | b"vert" | b"frag" | b"geom" | b"comp" if enabled_mask.has(LangId::Glsl) => return Some(LangId::Glsl),
            b"hlsl" if enabled_mask.has(LangId::Hlsl) => return Some(LangId::Hlsl),
            b"lisp" if enabled_mask.has(LangId::CommonLisp) => return Some(LangId::CommonLisp),
            b"psm1" | b"psd1" if enabled_mask.has(LangId::PowerShell) => return Some(LangId::PowerShell),
            b"fish" if enabled_mask.has(LangId::Fish) => return Some(LangId::Fish),
            b"html" if enabled_mask.has(LangId::Html) => return Some(LangId::Html),
            b"less" => {
                if enabled_mask.has(LangId::Less) {
                    return Some(LangId::Less);
                }
                if enabled_mask.has(LangId::Css) {
                    return Some(LangId::Css);
                }
            }
            b"scss" | b"sass" if enabled_mask.has(LangId::Sass) => return Some(LangId::Sass),
            b"wast" if enabled_mask.has(LangId::Wat) => return Some(LangId::Wat),
            b"vhdl" if enabled_mask.has(LangId::Vhdl) => return Some(LangId::Vhdl),
            b"purs" if enabled_mask.has(LangId::PureScript) => return Some(LangId::PureScript),
            b"vala" | b"vapi" if enabled_mask.has(LangId::Vala) => return Some(LangId::Vala),
            b"chpl" if enabled_mask.has(LangId::Chapel) => return Some(LangId::Chapel),
            b"pony" if enabled_mask.has(LangId::Pony) => return Some(LangId::Pony),
            b"cson" if enabled_mask.has(LangId::CoffeeScript) => return Some(LangId::CoffeeScript),
            b"move" if enabled_mask.has(LangId::Move) => return Some(LangId::Move),
            b"raku" if enabled_mask.has(LangId::Raku) => return Some(LangId::Raku),
            b"wren" if enabled_mask.has(LangId::Wren) => return Some(LangId::Wren),
            b"stan" if enabled_mask.has(LangId::Stan) => return Some(LangId::Stan),
            b"shen" if enabled_mask.has(LangId::Shen) => return Some(LangId::Shen),
            b"abap" if enabled_mask.has(LangId::Abap) => return Some(LangId::Abap),
            b"agda" if enabled_mask.has(LangId::Agda) => return Some(LangId::Agda),
            b"prql" if enabled_mask.has(LangId::Prql) => return Some(LangId::Prql),
            b"lean" if enabled_mask.has(LangId::Lean) => return Some(LangId::Lean),
            b"reds" if enabled_mask.has(LangId::Red) => return Some(LangId::Red),
            b"koka" if enabled_mask.has(LangId::Koka) => return Some(LangId::Koka),
            b"rexx" if enabled_mask.has(LangId::Rexx) => return Some(LangId::Rexx),
            b"pmod" | b"pike" if enabled_mask.has(LangId::Pike) => return Some(LangId::Pike),
            b"scad" if enabled_mask.has(LangId::OpenSCAD) => return Some(LangId::OpenSCAD),
            b"carp" if enabled_mask.has(LangId::Carp) => return Some(LangId::Carp),
            b"moon" if enabled_mask.has(LangId::MoonScript) => return Some(LangId::MoonScript),
            b"clar" if enabled_mask.has(LangId::Clarity) => return Some(LangId::Clarity),
            b"mlir" if enabled_mask.has(LangId::Mlir) => return Some(LangId::Mlir),
            b"pact" if enabled_mask.has(LangId::Pact) => return Some(LangId::Pact),
            b"abnf" if enabled_mask.has(LangId::Abnf) => return Some(LangId::Abnf),
            b"dats" | b"sats" | b"hats" if enabled_mask.has(LangId::Ats) => return Some(LangId::Ats),
            b"plot" if enabled_mask.has(LangId::Gnuplot) => return Some(LangId::Gnuplot),
            b"scpt" if enabled_mask.has(LangId::AppleScript) => return Some(LangId::AppleScript),
            _ => {}
        }
        return None;
    }
    if len >= 7 && name[len - 6] == b'.' {
        if !has_stem(name, len - 6) {
            return None;
        }
        let ext = [
            name[len - 5] | 0x20,
            name[len - 4] | 0x20,
            name[len - 3] | 0x20,
            name[len - 2] | 0x20,
            name[len - 1] | 0x20,
        ];
        if &ext == b"phtml" && enabled_mask.has(LangId::Php) {
            return Some(LangId::Php);
        }
        if &ext == b"swift" && enabled_mask.has(LangId::Swift) {
            return Some(LangId::Swift);
        }
        if &ext == b"scala" && enabled_mask.has(LangId::Scala) {
            return Some(LangId::Scala);
        }
        if &ext == b"gleam" && enabled_mask.has(LangId::Gleam) {
            return Some(LangId::Gleam);
        }
        if &ext == b"xhtml" && enabled_mask.has(LangId::Html) {
            return Some(LangId::Html);
        }
        if &ext == b"astro" && enabled_mask.has(LangId::Astro) {
            return Some(LangId::Astro);
        }
        if &ext == b"proto" && enabled_mask.has(LangId::Protobuf) {
            return Some(LangId::Protobuf);
        }
        if &ext == b"capnp" && enabled_mask.has(LangId::CapnProto) {
            return Some(LangId::CapnProto);
        }
        if &ext == b"dhall" && enabled_mask.has(LangId::Dhall) {
            return Some(LangId::Dhall);
        }
        if &ext == b"bicep" && enabled_mask.has(LangId::Bicep) {
            return Some(LangId::Bicep);
        }
        if &ext == b"cairo" && enabled_mask.has(LangId::Cairo) {
            return Some(LangId::Cairo);
        }
        if &ext == b"janet" && enabled_mask.has(LangId::Janet) {
            return Some(LangId::Janet);
        }
        if &ext == b"slang" && enabled_mask.has(LangId::Slang) {
            return Some(LangId::Slang);
        }
        if &ext == b"lagda" && enabled_mask.has(LangId::Agda) {
            return Some(LangId::Agda);
        }
        if &ext == b"dylan" && enabled_mask.has(LangId::Dylan) {
            return Some(LangId::Dylan);
        }
        if &ext == b"xtend" && enabled_mask.has(LangId::Xtend) {
            return Some(LangId::Xtend);
        }
        if &ext == b"spice" && enabled_mask.has(LangId::Spice) {
            return Some(LangId::Spice);
        }
    }
    if len >= 8 && name[len - 7] == b'.' {
        if !has_stem(name, len - 7) {
            return None;
        }
        let ext = [
            name[len - 6] | 0x20,
            name[len - 5] | 0x20,
            name[len - 4] | 0x20,
            name[len - 3] | 0x20,
            name[len - 2] | 0x20,
            name[len - 1] | 0x20,
        ];
        if &ext == b"nimble" && enabled_mask.has(LangId::Nim) {
            return Some(LangId::Nim);
        }
        if &ext == b"groovy" && enabled_mask.has(LangId::Groovy) {
            return Some(LangId::Groovy);
        }
        if &ext == b"gradle" && enabled_mask.has(LangId::Groovy) {
            return Some(LangId::Groovy);
        }
        if &ext == b"svelte" && enabled_mask.has(LangId::Svelte) {
            return Some(LangId::Svelte);
        }
        if &ext == b"tfvars" && enabled_mask.has(LangId::Hcl) {
            return Some(LangId::Hcl);
        }
        if &ext == b"coffee" && enabled_mask.has(LangId::CoffeeScript) {
            return Some(LangId::CoffeeScript);
        }
        if &ext == b"thrift" && enabled_mask.has(LangId::Thrift) {
            return Some(LangId::Thrift);
        }
        if &ext == b"prisma" && enabled_mask.has(LangId::Prisma) {
            return Some(LangId::Prisma);
        }
        if &ext == b"smithy" && enabled_mask.has(LangId::Smithy) {
            return Some(LangId::Smithy);
        }
        if &ext == b"ceylon" && enabled_mask.has(LangId::Ceylon) {
            return Some(LangId::Ceylon);
        }
        if &ext == b"prolog" && enabled_mask.has(LangId::Prolog) {
            return Some(LangId::Prolog);
        }
        if &ext == b"opencl" && enabled_mask.has(LangId::OpenCL) {
            return Some(LangId::OpenCL);
        }
        if &ext == b"cypher" && enabled_mask.has(LangId::Cypher) {
            return Some(LangId::Cypher);
        }
        if &ext == b"factor" && enabled_mask.has(LangId::Factor) {
            return Some(LangId::Factor);
        }
        if &ext == b"sparql" && enabled_mask.has(LangId::Sparql) {
            return Some(LangId::Sparql);
        }
        if &ext == b"oberon" && enabled_mask.has(LangId::Oberon) {
            return Some(LangId::Oberon);
        }
    }
    if len >= 9 && name[len - 8] == b'.' {
        if !has_stem(name, len - 8) {
            return None;
        }
        let ext = [
            name[len - 7] | 0x20,
            name[len - 6] | 0x20,
            name[len - 5] | 0x20,
            name[len - 4] | 0x20,
            name[len - 3] | 0x20,
            name[len - 2] | 0x20,
            name[len - 1] | 0x20,
        ];
        if &ext == b"graphql" && enabled_mask.has(LangId::Graphql) {
            return Some(LangId::Graphql);
        }
        if &ext == b"trigger" && enabled_mask.has(LangId::Apex) {
            return Some(LangId::Apex);
        }
        if &ext == b"jsonnet" && enabled_mask.has(LangId::Jsonnet) {
            return Some(LangId::Jsonnet);
        }
        if &ext == b"rakumod" && enabled_mask.has(LangId::Raku) {
            return Some(LangId::Raku);
        }
        if &ext == b"feature" && enabled_mask.has(LangId::Gherkin) {
            return Some(LangId::Gherkin);
        }
        if &ext == b"logtalk" && enabled_mask.has(LangId::Logtalk) {
            return Some(LangId::Logtalk);
        }
        if &ext == b"gnuplot" && enabled_mask.has(LangId::Gnuplot) {
            return Some(LangId::Gnuplot);
        }
    }
    if len >= 13 && name[len - 12] == b'.' {
        if !has_stem(name, len - 12) {
            return None;
        }
        let ext = [
            name[len - 11] | 0x20,
            name[len - 10] | 0x20,
            name[len - 9] | 0x20,
            name[len - 8] | 0x20,
            name[len - 7] | 0x20,
            name[len - 6] | 0x20,
            name[len - 5] | 0x20,
            name[len - 4] | 0x20,
            name[len - 3] | 0x20,
            name[len - 2] | 0x20,
            name[len - 1] | 0x20,
        ];
        if &ext == b"applescript" && enabled_mask.has(LangId::AppleScript) {
            return Some(LangId::AppleScript);
        }
    }
    if len >= 11 && name[len - 10] == b'.' {
        if !has_stem(name, len - 10) {
            return None;
        }
        let ext = [
            name[len - 9] | 0x20,
            name[len - 8] | 0x20,
            name[len - 7] | 0x20,
            name[len - 6] | 0x20,
            name[len - 5] | 0x20,
            name[len - 4] | 0x20,
            name[len - 3] | 0x20,
            name[len - 2] | 0x20,
            name[len - 1] | 0x20,
        ];
        if &ext == b"libsonnet" && enabled_mask.has(LangId::Jsonnet) {
            return Some(LangId::Jsonnet);
        }
    }
    if len >= 7 && name[len - 6] == b'.' {
        let ext = [
            name[len - 5] | 0x20,
            name[len - 4] | 0x20,
            name[len - 3] | 0x20,
            name[len - 2] | 0x20,
            name[len - 1] | 0x20,
        ];
        if &ext == b"cmake" && enabled_mask.has(LangId::CMake) {
            return Some(LangId::CMake);
        }
    }
    None
}

#[inline(always)]
pub(crate) fn get_basename(w: &[u8]) -> &[u8] {
    let mut k = w.len();
    while k > 0 {
        let b = w[k - 1];
        if b == b'/' || b == b'\\' {
            return &w[k..];
        }
        k -= 1;
    }
    w
}

#[inline(always)]
pub fn detect_shebang(content: &[u8], enabled_mask: LangMask) -> Option<LangId> {
    if content.len() < 3 || content[0] != b'#' || content[1] != b'!' {
        return None;
    }

    let mut i = 2;
    while i < content.len() && (content[i] == b' ' || content[i] == b'\t') {
        i += 1;
    }

    let mut line_end = i;
    while line_end < content.len() && content[line_end] != b'\n' && content[line_end] != b'\r' {
        line_end += 1;
    }

    while line_end > i && (content[line_end - 1] == b' ' || content[line_end - 1] == b'\t') {
        line_end -= 1;
    }

    let mut words = [&b""[..]; 8];
    let mut word_count = 0;
    let mut p = i;
    while p < line_end && word_count < 8 {
        while p < line_end && (content[p] == b' ' || content[p] == b'\t') {
            p += 1;
        }
        if p >= line_end {
            break;
        }
        let start = p;
        while p < line_end && content[p] != b' ' && content[p] != b'\t' {
            p += 1;
        }
        words[word_count] = &content[start..p];
        word_count += 1;
    }

    if word_count == 0 {
        return None;
    }

    let mut prog = get_basename(words[0]);
    if prog == b"env" {
        let mut idx = 1;
        while idx < word_count && words[idx].starts_with(b"-") {
            idx += 1;
        }
        if idx < word_count {
            prog = get_basename(words[idx]);
        } else {
            return None;
        }
    }

    if enabled_mask.has(LangId::Bash)
        && (prog == b"bash" || prog == b"sh" || prog == b"zsh" || prog == b"dash" || prog == b"ash")
    {
        return Some(LangId::Bash);
    }
    if enabled_mask.has(LangId::Python) && prog.starts_with(b"python") {
        return Some(LangId::Python);
    }
    if enabled_mask.has(LangId::Perl) && prog.starts_with(b"perl") {
        return Some(LangId::Perl);
    }
    if enabled_mask.has(LangId::Ruby) && prog == b"ruby" {
        return Some(LangId::Ruby);
    }
    if enabled_mask.has(LangId::Fish) && prog == b"fish" {
        return Some(LangId::Fish);
    }
    if enabled_mask.has(LangId::Awk) && (prog == b"awk" || prog == b"gawk" || prog == b"mawk" || prog == b"nawk") {
        return Some(LangId::Awk);
    }
    if enabled_mask.has(LangId::Tcl) && (prog == b"tclsh" || prog == b"wish") {
        return Some(LangId::Tcl);
    }
    if enabled_mask.has(LangId::JavaScript) && (prog == b"node" || prog == b"nodejs") {
        return Some(LangId::JavaScript);
    }
    if enabled_mask.has(LangId::Crystal) && prog == b"crystal" {
        return Some(LangId::Crystal);
    }

    None
}

#[inline(always)]
pub fn parse_into(lang: LangId, content: &[u8], stats: &mut LangStats) {
    if content.is_empty() {
        return;
    }
    let idx = lang as usize;
    let spec = &SPECS[idx];
    let (offsets, _) = &*KW_META;
    let off = offsets[idx];
    let cnt = spec.keywords.len();
    let mut pr = ParseResult {
        keyword_counts: &mut stats.kw_counts[off..off + cnt],
        total_keywords: 0,
        lines_processed: 0,
        code_lines: 0,
        comment_lines: 0,
        blank_lines: 0,
    };
    lexer_parse_into(spec, content, &mut pr);
    stats.lines[idx] += pr.lines_processed;
    stats.code[idx] += pr.code_lines;
    stats.comments[idx] += pr.comment_lines;
    stats.blanks[idx] += pr.blank_lines;
    stats.keywords[idx] += pr.total_keywords;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc;

    fn line_metrics(lang: LangId, content: &[u8]) -> [i64; 4] {
        let mut stats = LangStats::default();
        parse_into(lang, content, &mut stats);
        [
            stats.lines(lang),
            stats.code_lines(lang),
            stats.comment_lines(lang),
            stats.blank_lines(lang),
        ]
    }

    #[test]
    fn test_final_line_without_newline_all_languages() {
        for lang in ALL_LANGS {
            let cmt: &str = match lang {
                LangId::Python
                | LangId::Perl
                | LangId::Ruby
                | LangId::Bash
                | LangId::Nim
                | LangId::Elixir
                | LangId::Julia
                | LangId::R
                | LangId::Mojo
                | LangId::Tcl
                | LangId::Toml
                | LangId::Yaml
                | LangId::Dockerfile
                | LangId::Makefile
                | LangId::CMake
                | LangId::Fish
                | LangId::Awk
                | LangId::PowerShell
                | LangId::Graphql
                | LangId::Nix
                | LangId::Hcl
                | LangId::Meson
                | LangId::Starlark
                | LangId::Justfile
                | LangId::Crystal
                | LangId::CoffeeScript
                | LangId::CapnProto
                | LangId::Vyper
                | LangId::Raku
                | LangId::Janet
                | LangId::GDScript
                | LangId::Prql
                | LangId::Nickel
                | LangId::Uiua
                | LangId::Bqn
                | LangId::Gherkin
                | LangId::Sparql
                | LangId::Gnuplot
                | LangId::LiveScript => "#",
                LangId::Lua | LangId::Sql | LangId::Haskell | LangId::Ada | LangId::Vhdl | LangId::Elm | LangId::PureScript | LangId::Dhall | LangId::Idris | LangId::Agda | LangId::Lean | LangId::Eiffel | LangId::Alloy | LangId::AppleScript | LangId::MoonScript => "--",
                LangId::OCaml | LangId::Sml | LangId::Modula2 | LangId::Modula3 | LangId::Oberon => "(*",
                LangId::Shen => "\\*",
                LangId::Fortran | LangId::Factor => "!",
                LangId::Erlang | LangId::Matlab | LangId::Tex | LangId::Prolog | LangId::PostScript | LangId::Logtalk | LangId::Txl => "%",
                LangId::Racket | LangId::AutoHotkey | LangId::Fennel | LangId::Hy | LangId::EmacsLisp | LangId::Firrtl | LangId::AutoIt | LangId::Red | LangId::Rebol | LangId::Carp | LangId::Clarity | LangId::Pact | LangId::Abnf => ";",
                LangId::BlitzMax | LangId::Vba => "'",
                LangId::Q => "/",
                LangId::JLang => "NB. ",
                LangId::Spice => "*",
                LangId::Svelte | LangId::Vue | LangId::Astro => "<!--",
                LangId::Clojure | LangId::Scheme | LangId::Assembly | LangId::CommonLisp | LangId::Llvm => ";",
                LangId::Wat => ";;",
                LangId::Cobol => "*>",
                LangId::Html | LangId::Xml => "<!--",
                LangId::Json => "//",
                LangId::Smalltalk | LangId::VimScript | LangId::Abap => "\"",
                LangId::Forth => "\\",
                LangId::Batch => "::",
                _ => "//",
            };
            let mut samples: Vec<String> = vec![
                "a\nb".to_string(),
                "a\n\nb".to_string(),
                "\"x\ny\"".to_string(),
                "a\n   ".to_string(),
                "a".to_string(),
            ];
            if lang != LangId::Json {
                samples.push(format!("a\n{cmt} c"));
                samples.push(format!("a\nb {cmt} c"));
                samples.push(format!("{cmt} c"));
            }
            if !matches!(
                lang,
                LangId::Python
                    | LangId::Perl
                    | LangId::Zig
                    | LangId::Lua
                    | LangId::Ruby
                    | LangId::Bash
                    | LangId::Haskell
                    | LangId::OCaml
                    | LangId::Gleam
                    | LangId::Nim
                    | LangId::Fortran
                    | LangId::Elixir
                    | LangId::Erlang
                    | LangId::Julia
                    | LangId::R
                    | LangId::Matlab
                    | LangId::Mojo
                    | LangId::FSharp
                    | LangId::Ada
                    | LangId::Clojure
                    | LangId::Tcl
                    | LangId::Scheme
                    | LangId::Json
                    | LangId::Toml
                    | LangId::Yaml
                    | LangId::Dockerfile
                    | LangId::Makefile
                    | LangId::CMake
                    | LangId::CommonLisp
                    | LangId::Fish
                    | LangId::Awk
                    | LangId::Hare
                    | LangId::Html
                    | LangId::Xml
                    | LangId::Graphql
                    | LangId::Cobol
                    | LangId::Vhdl
                    | LangId::PowerShell
                    | LangId::Pascal
                    | LangId::Llvm
                    | LangId::Wat
                    | LangId::Tex
                    | LangId::Elm
                    | LangId::PureScript
                    | LangId::Racket
                    | LangId::Sml
                    | LangId::Meson
                    | LangId::Starlark
                    | LangId::Justfile
                    | LangId::Crystal
                    | LangId::Ballerina
                    | LangId::CoffeeScript
                    | LangId::VimScript
                    | LangId::Batch
                    | LangId::Prisma
                    | LangId::CapnProto
                    | LangId::Cue
                    | LangId::Nickel
                    | LangId::Dhall
                    | LangId::Cairo
                    | LangId::Vyper
                    | LangId::Fennel
                    | LangId::Hy
                    | LangId::EmacsLisp
                    | LangId::Raku
                    | LangId::Forth
                    | LangId::Smalltalk
                    | LangId::Janet
                    | LangId::Idris
                    | LangId::Shen
                    | LangId::Firrtl
                    | LangId::Abap
                    | LangId::GDScript
                    | LangId::Agda
                    | LangId::PostScript
                    | LangId::Prql
                    | LangId::Q
                    | LangId::AutoIt
                    | LangId::Lean
                    | LangId::Uiua
                    | LangId::Bqn
                    | LangId::Gherkin
                    | LangId::Eiffel
                    | LangId::Red
                    | LangId::Modula2
                    | LangId::Rebol
                    | LangId::Factor
                    | LangId::Sparql
                    | LangId::AppleScript
                    | LangId::Carp
                    | LangId::MoonScript
                    | LangId::Modula3
                    | LangId::Oberon
                    | LangId::Clarity
                    | LangId::BlitzMax
                    | LangId::Gnuplot
                    | LangId::Mlir
                    | LangId::Txl
                    | LangId::Pact
                    | LangId::Vba
                    | LangId::Abnf
                    | LangId::JLang
                    | LangId::Spice
            ) {
                samples.push("a\n/* x\ny */".to_string());
                samples.push("a\n/* x\ny */   ".to_string());
                samples.push("a /* x\ny".to_string());
                samples.push("a\n/* x */ b".to_string());
                assert_eq!(line_metrics(lang, b"a\n/* x\ny */   "), [3, 1, 2, 0], "{}", lang.name());
            }
            if lang == LangId::Scheme || lang == LangId::CommonLisp || lang == LangId::Racket {
                samples.push("a\n#| x\ny |#".to_string());
                samples.push("a #| x\ny".to_string());
                samples.push("a\n#| x |# b".to_string());
            }
            if lang == LangId::Wat {
                samples.push("a\n(; x\ny ;)".to_string());
                samples.push("a (; x\ny".to_string());
                samples.push("a\n(; x ;) b".to_string());
            }
            if lang == LangId::Haskell || lang == LangId::Elm || lang == LangId::PureScript || lang == LangId::Dhall || lang == LangId::Idris || lang == LangId::Agda {
                samples.push("a\n{- x\ny -}".to_string());
                samples.push("a {- x\ny".to_string());
                samples.push("a\n{- x -} b".to_string());
            }
            if lang == LangId::Lean {
                samples.push("a\n/- x\ny -/".to_string());
                samples.push("a /- x\ny".to_string());
                samples.push("a\n/- x -/ b".to_string());
            }
            if lang == LangId::Shen {
                samples.push("a\n\\* x\ny *\\".to_string());
                samples.push("a \\* x\ny".to_string());
                samples.push("a\n\\* x *\\ b".to_string());
            }
            if lang == LangId::OCaml || lang == LangId::FSharp || lang == LangId::Pascal || lang == LangId::Sml || lang == LangId::Modula2 || lang == LangId::AppleScript || lang == LangId::Modula3 || lang == LangId::Oberon {
                samples.push("a\n(* x\ny *)".to_string());
                samples.push("a (* x\ny".to_string());
                samples.push("a\n(* x *) b".to_string());
            }
            if lang == LangId::Pascal {
                samples.push("a\n{ x\ny }".to_string());
                samples.push("a { x\ny".to_string());
                samples.push("a\n{ x } b".to_string());
            }
            if lang == LangId::PowerShell {
                samples.push("a\n<# x\ny #>".to_string());
                samples.push("a <# x\ny".to_string());
                samples.push("a\n<# x #> b".to_string());
            }
            if lang == LangId::Html
                || lang == LangId::Xml
                || lang == LangId::Svelte
                || lang == LangId::Vue
                || lang == LangId::Astro
            {
                samples.push("a\n<!-- x\ny -->".to_string());
                samples.push("a <!-- x\ny".to_string());
                samples.push("a\n<!-- x --> b".to_string());
            }
            if lang == LangId::D {
                samples.push("a\n/+ x\ny +/".to_string());
                samples.push("a /+ x\ny".to_string());
                samples.push("a\n/+ x +/ b".to_string());
            }
            if lang == LangId::Nim {
                samples.push("a\n#[ x\ny ]#".to_string());
                samples.push("a #[ x\ny".to_string());
                samples.push("a\n#[ x ]# b".to_string());
            }
            if lang == LangId::Julia {
                samples.push("a\n#= x\ny =#".to_string());
                samples.push("a #= x\ny".to_string());
                samples.push("a\n#= x =# b".to_string());
                samples.push("y = A'\nif x\n  c = '\\''\nend\n# c".to_string());
            }
            if lang == LangId::Matlab {
                samples.push("a\n%{\nx\n%}".to_string());
                samples.push("a %{\nx".to_string());
                samples.push("a\n%{ x %} b".to_string());
            }
            if lang == LangId::Lua {
                samples.push("a\n--[[ x\ny ]]".to_string());
                samples.push("a --[[ x\ny".to_string());
                samples.push("a\n--[[ x ]] b".to_string());
            }
            if lang == LangId::Sql {
                samples.push("SELECT 'a\\\nb'".to_string());
                samples.push("'\\".to_string());
            }
            if lang == LangId::OCaml {
                samples.push("let x = {a = 1} | {b = 2}\n(* c *)".to_string());
                samples.push("type 'a t = 'a\nlet x = 'c'\n(* c *)".to_string());
            }
            if lang == LangId::FSharp {
                samples.push("type 'a t = 'a\nlet x = 'c'\n// c".to_string());
            }
            if lang == LangId::Haskell || lang == LangId::Elm || lang == LangId::PureScript || lang == LangId::Dhall {
                samples.push("f x' = x'' + 1\nc = '\\''\n-- c".to_string());
            }
            if lang == LangId::Nix {
                samples.push("''\n#".to_string());
            }
            if lang == LangId::Racket {
                samples.push("a\n#;   ".to_string());
                samples.push("#;(define (f x)\n  (if x 1 2))\n(let ([y 3]) y)".to_string());
                samples.push("#;\n(define x 1)".to_string());
                samples.push("#; ; note\n(define x 1)".to_string());
                samples.push("#;\n\n(define x 1)".to_string());
                samples.push("#; #| block\nnote |#\n(define x 1)".to_string());
                samples.push("#;#;\n(define a 1)\n(let ([x 2]) x)\n(if 1 2 3)".to_string());
                samples.push("a\n#; ; orphan".to_string());
                samples.push("a\n#;\n; orphan".to_string());
            }
            if lang == LangId::Scheme {
                samples.push("#;(define (f x)\n  (if x 1 2))\n(let ([y 3]) y)".to_string());
                samples.push("#;\n(define x 1)".to_string());
                samples.push("#; ; note\n(define x 1)".to_string());
                samples.push("#;\n\n(define x 1)".to_string());
                samples.push("#; #| block\nnote |#\n(define x 1)".to_string());
                samples.push("#;#;\n(define a 1)\n(let ([x 2]) x)\n(if 1 2 3)".to_string());
                samples.push("a\n#; ; orphan".to_string());
                samples.push("a\n#;\n; orphan".to_string());
            }
            if lang == LangId::Clojure {
                samples.push("#_(defn f [x] (if x 1 2))\n(let [y 3] y)".to_string());
                samples.push("#_\n(defn f [x] x)".to_string());
                samples.push("#_ ; note\n(def x 1)".to_string());
                samples.push("#_\n\n(def x 1)".to_string());
                samples.push("a\n#_ ; orphan".to_string());
                samples.push("#_#_ (def a 1)\n(def b 2)\n(when true 1)".to_string());
                samples.push("(let [x# 1]\n  x#)".to_string());
            }
            if lang == LangId::Fortran {
                samples.push(
                    "call foo()\n  contains\n  cycle\nc = 1\nC fixed comment\n* star comment\n! bang comment"
                        .to_string(),
                );
                samples.push("  * code\n! comment".to_string());
            }
            if lang == LangId::Cobol {
                samples.push("000100* SEQ COMMENT\n000200 DISPLAY 'HI'.".to_string());
                samples.push(
                    "000100/ PAGE COMMENT\n      * SPACE COMMENT\n000300 MOVE A TO B."
                        .to_string(),
                );
                samples.push("foobar*2\n*> inline".to_string());
            }
            if lang == LangId::Matlab {
                samples.push("y = A';\nif x\nend\n% c".to_string());
                samples.push("B = (a + b)' + [1]' + c{1}' + A.';\n% c".to_string());
            }
            if lang == LangId::SystemVerilog {
                samples.push("logic a = 1'b0;\nmodule m;\nendmodule\n// c".to_string());
                samples.push("wire x = '0;\n// c".to_string());
            }
            if lang == LangId::Perl {
                samples.push("a\n=pod\nx\ny".to_string());
                samples.push("a\n__END__\nx\ny".to_string());
                samples.push("my $x\n  =shift;\n# c".to_string());
                samples.push("my $__END__ = 1;\n# c".to_string());
                samples.push("__END__ = 1\n# c".to_string());
                samples.push("=pod\n=cut\nx".to_string());
            }
            if lang == LangId::Ruby {
                samples.push("a\n=begin\nx\n=end".to_string());
                samples.push("a\n__END__\nx\ny".to_string());
                samples.push("__END__ = 1\n# c".to_string());
            }
            for s in &samples {
                let without = line_metrics(lang, s.as_bytes());
                let with = line_metrics(lang, format!("{s}\n").as_bytes());
                assert_eq!(without, with, "{} sample {:?}", lang.name(), s);
                assert_eq!(
                    without[0],
                    without[1] + without[2] + without[3],
                    "{} sample {:?}",
                    lang.name(),
                    s
                );
                let s_crlf = s.replace('\n', "\r\n");
                assert_eq!(
                    line_metrics(lang, s_crlf.as_bytes()),
                    without,
                    "{} crlf sample {:?}",
                    lang.name(),
                    s
                );
                assert_eq!(
                    line_metrics(lang, format!("{s_crlf}\r\n").as_bytes()),
                    without,
                    "{} crlf+eol sample {:?}",
                    lang.name(),
                    s
                );
            }
            assert_eq!(line_metrics(lang, b"a\nb"), [2, 2, 0, 0], "{}", lang.name());
            if lang != LangId::Json {
                assert_eq!(
                    line_metrics(lang, format!("a\n{cmt} c").as_bytes()),
                    [2, 1, 1, 0],
                    "{}",
                    lang.name()
                );
            }
        }
        assert_eq!(line_metrics(LangId::Sql, b"SELECT 'a\\\nb';\n"), [2, 2, 0, 0]);
        assert_eq!(
            line_metrics(LangId::OCaml, b"let x = {a = 1} | {b = 2}\n(* c *)\n"),
            [2, 1, 1, 0]
        );
        assert_eq!(line_metrics(LangId::Nix, b"''\n#\n"), [2, 2, 0, 0]);
        assert_eq!(line_metrics(LangId::Racket, b"a\n#;   \n"), [2, 1, 1, 0]);
        for lang in [LangId::Racket, LangId::Scheme] {
            assert_eq!(
                line_metrics(lang, b"#;(define (f x)\n  (if x 1 2))\n(let ([y 3]) y)\n"),
                [3, 1, 2, 0],
                "{}",
                lang.name()
            );
            assert_eq!(
                line_metrics(lang, b"#;\n(define x 1)\n"),
                [2, 0, 2, 0],
                "{}",
                lang.name()
            );
            let mut kw_stats = LangStats::default();
            parse_into(
                lang,
                b"#;(define (f x) (if x 1 2))\n(let ([y 3]) y)\n",
                &mut kw_stats,
            );
            assert_eq!(kw_stats.total_keywords(lang), 1, "{}", lang.name());
        }
        assert_eq!(line_metrics(LangId::Perl, b"my $x\n  =shift;\n# c\n"), [3, 2, 1, 0]);
        assert_eq!(line_metrics(LangId::Perl, b"my $__END__ = 1;\n# c\n"), [2, 1, 1, 0]);
        assert_eq!(line_metrics(LangId::Perl, b"__END__ = 1;\n# c\n"), [2, 1, 1, 0]);
        assert_eq!(line_metrics(LangId::Ruby, b"puts __END__\n# c\n"), [2, 1, 1, 0]);
        assert_eq!(line_metrics(LangId::Ruby, b"__END__ = 1\n# c\n"), [2, 1, 1, 0]);
        for lang in [LangId::Racket, LangId::Scheme] {
            assert_eq!(
                line_metrics(lang, b"#; ; note\n(define x 1)\n"),
                [2, 0, 2, 0],
                "{}",
                lang.name()
            );
            assert_eq!(
                line_metrics(lang, b"#;\n\n(define x 1)\n"),
                [3, 0, 3, 0],
                "{}",
                lang.name()
            );
            assert_eq!(
                line_metrics(lang, b"#; #| block\nnote |#\n(define x 1)\n"),
                [3, 0, 3, 0],
                "{}",
                lang.name()
            );
            let mut kw_stats = LangStats::default();
            parse_into(
                lang,
                b"#;#;\n(define a 1)\n(let ([x 2]) x)\n(if 1 2 3)\n",
                &mut kw_stats,
            );
            assert_eq!(
                [
                    kw_stats.lines(lang),
                    kw_stats.code_lines(lang),
                    kw_stats.comment_lines(lang),
                    kw_stats.blank_lines(lang),
                ],
                [4, 1, 3, 0],
                "{}",
                lang.name()
            );
            assert_eq!(kw_stats.total_keywords(lang), 1, "{}", lang.name());
            assert_eq!(line_metrics(lang, b"a\n#; ; orphan\n"), [2, 1, 1, 0], "{}", lang.name());
            assert_eq!(line_metrics(lang, b"a\n#;\n; orphan\n"), [3, 1, 2, 0], "{}", lang.name());
        }
        assert_eq!(
            line_metrics(LangId::Clojure, b"#_(defn f [x] (if x 1 2))\n(let [y 3] y)\n"),
            [2, 1, 1, 0]
        );
        assert_eq!(
            line_metrics(LangId::Clojure, b"#_ ; note\n(def x 1)\n"),
            [2, 0, 2, 0]
        );
        assert_eq!(
            line_metrics(LangId::Clojure, b"#_\n\n(def x 1)\n"),
            [3, 0, 3, 0]
        );
        assert_eq!(
            line_metrics(LangId::Clojure, b"a\n#_ ; orphan\n"),
            [2, 1, 1, 0]
        );
        let mut clj_kw = LangStats::default();
        parse_into(
            LangId::Clojure,
            b"#_#_(def a 1)\n(def b 2)\n(let [x# 1]\n  (when x# 2))\n",
            &mut clj_kw,
        );
        assert_eq!(
            [
                clj_kw.lines(LangId::Clojure),
                clj_kw.code_lines(LangId::Clojure),
                clj_kw.comment_lines(LangId::Clojure),
                clj_kw.blank_lines(LangId::Clojure),
            ],
            [4, 2, 2, 0]
        );
        assert_eq!(clj_kw.total_keywords(LangId::Clojure), 2);
        assert_eq!(
            line_metrics(
                LangId::Fortran,
                b"call foo()\n  contains\n  cycle\nc = 1\nC fixed comment\n* star comment\n! bang comment\n"
            ),
            [7, 4, 3, 0]
        );
        assert_eq!(line_metrics(LangId::Fortran, b"  * code\n! comment\n"), [2, 1, 1, 0]);
        let mut cobol_kw = LangStats::default();
        parse_into(
            LangId::Cobol,
            b"000100* SEQ COMMENT\n000200 DISPLAY 'HI'.\n000300/ PAGE\n      * SPACE\n",
            &mut cobol_kw,
        );
        assert_eq!(
            [
                cobol_kw.lines(LangId::Cobol),
                cobol_kw.code_lines(LangId::Cobol),
                cobol_kw.comment_lines(LangId::Cobol),
                cobol_kw.blank_lines(LangId::Cobol),
            ],
            [4, 1, 3, 0]
        );
        assert_eq!(cobol_kw.total_keywords(LangId::Cobol), 1);
        assert_eq!(line_metrics(LangId::Cobol, b"foobar*2\n*> inline\n"), [2, 1, 1, 0]);
        let mut matlab_kw = LangStats::default();
        parse_into(
            LangId::Matlab,
            b"y = A';\nif x\n  B = (a + b)' + [1]' + c{1}' + A.';\nend\n% c\n",
            &mut matlab_kw,
        );
        assert_eq!(
            [
                matlab_kw.lines(LangId::Matlab),
                matlab_kw.code_lines(LangId::Matlab),
                matlab_kw.comment_lines(LangId::Matlab),
                matlab_kw.blank_lines(LangId::Matlab),
            ],
            [5, 4, 1, 0]
        );
        assert_eq!(matlab_kw.total_keywords(LangId::Matlab), 2);
        let mut sv_kw = LangStats::default();
        parse_into(
            LangId::SystemVerilog,
            b"logic a = 1'b0;\nwire y = '0;\nmodule m;\nendmodule\n// c\n",
            &mut sv_kw,
        );
        assert_eq!(
            [
                sv_kw.lines(LangId::SystemVerilog),
                sv_kw.code_lines(LangId::SystemVerilog),
                sv_kw.comment_lines(LangId::SystemVerilog),
                sv_kw.blank_lines(LangId::SystemVerilog),
            ],
            [5, 4, 1, 0]
        );
        assert_eq!(sv_kw.total_keywords(LangId::SystemVerilog), 3);
        assert_eq!(
            line_metrics(LangId::OCaml, b"type 'a t = 'a\nlet x = 'c'\n(* c *)\n"),
            [3, 2, 1, 0]
        );
        assert_eq!(
            line_metrics(LangId::FSharp, b"type 'a t = 'a\nlet x = 'c'\n// c\n"),
            [3, 2, 1, 0]
        );
        for lang in [LangId::Haskell, LangId::Elm, LangId::PureScript] {
            assert_eq!(
                line_metrics(lang, b"f x' = x'' + 1\nc = '\\''\n-- c\n"),
                [3, 2, 1, 0],
                "{}",
                lang.name()
            );
        }
        let mut julia_kw = LangStats::default();
        parse_into(
            LangId::Julia,
            b"y = A'\nif x\n  c = '\\''\nend\n# c\n",
            &mut julia_kw,
        );
        assert_eq!(
            [
                julia_kw.lines(LangId::Julia),
                julia_kw.code_lines(LangId::Julia),
                julia_kw.comment_lines(LangId::Julia),
                julia_kw.blank_lines(LangId::Julia),
            ],
            [5, 4, 1, 0]
        );
        assert_eq!(julia_kw.total_keywords(LangId::Julia), 2);
        assert_eq!(
            line_metrics(LangId::Rust, "let u = 'é';\nlet b = b'\\'';\n// c\n".as_bytes()),
            [3, 2, 1, 0]
        );
    }

    #[test]
    fn test_count_newlines_saturation_and_boundaries() {
        assert_eq!(count_newlines_avx2(b""), 0);
        assert_eq!(count_newlines_avx2(b"a"), 0);
        assert_eq!(count_newlines_avx2(b"\n"), 1);

        for len in [1, 31, 32, 33, 63, 64, 65, 8159, 8160, 8161, 17000] {
            let all_nl = vec![b'\n'; len];
            assert_eq!(count_newlines_avx2(&all_nl), len);

            let no_nl = vec![b'x'; len];
            assert_eq!(count_newlines_avx2(&no_nl), 0);
        }
    }

    #[test]
    fn test_find_byte_and_star_slash_boundaries() {
        assert_eq!(find_byte_avx2(b"", b'x'), None);
        assert_eq!(find_star_slash(b""), None);
        assert_eq!(find_star_slash(b"*"), None);
        assert_eq!(find_star_slash(b"/"), None);
        assert_eq!(find_star_slash(b"/*"), None);

        for total_len in [2, 31, 32, 33, 63, 64, 65, 96, 100] {
            for pos in 0..total_len {
                let mut buf = vec![b'.'; total_len];
                buf[pos] = b'!';
                assert_eq!(find_byte_avx2(&buf, b'!'), Some(pos));
                assert_eq!(find_byte_avx2(&buf, b'?'), None);
            }

            for pos in 0..total_len - 1 {
                let mut buf = vec![b'.'; total_len];
                buf[pos] = b'*';
                buf[pos + 1] = b'/';
                assert_eq!(find_star_slash(&buf), Some(pos));
            }
        }
    }

    #[test]
    fn test_skip_comment_and_literal_edge_cases() {
        assert_eq!(skip_line_comment(b"no newline at all", 0), 17);
        assert_eq!(skip_line_comment(b"trailing backslash \\", 0), 20);
        assert_eq!(skip_line_comment(b"spliced \\\nstill comment\nnext", 0), 24);
        assert_eq!(
            skip_line_comment(b"spliced crlf \\\r\nstill comment\r\nnext", 0),
            31
        );

        assert_eq!(skip_literal(b"unclosed string", 0, b'"'), 15);
        assert_eq!(skip_literal(b"trailing escape \\", 0, b'"'), 17);
        assert_eq!(skip_literal(b"\\\\\"rest", 0, b'"'), 3);
        assert_eq!(skip_literal(b"\\\\\\\"\"rest", 0, b'"'), 5);

        for offset in 28..36 {
            let mut s = vec![b'a'; 80];
            s[offset] = b'\\';
            s[offset + 1] = b'"';
            s[offset + 10] = b'"';
            assert_eq!(skip_literal(&s, 0, b'"'), offset + 11);
        }

        assert_eq!(skip_html_comment(b"-->rest", 0), 3);
        assert_eq!(skip_html_comment(b"-> not end -->rest", 0), 14);
        assert_eq!(skip_html_comment(b"--->rest", 0), 4);
        assert_eq!(skip_html_comment(b"unclosed --", 0), 11);
    }

    #[test]
    fn test_detect_language_and_header_routing() {
        assert_eq!(detect_language(b"foo.c", LANG_ALL_MASK), Some(LangId::C));
        assert_eq!(detect_language(b"foo.h", LANG_ALL_MASK), Some(LangId::CHeader));
        assert_eq!(detect_language(b"foo.H", LANG_ALL_MASK), Some(LangId::CHeader));
        assert_eq!(
            detect_language(b"foo.cpp", LANG_ALL_MASK),
            Some(LangId::Cpp)
        );
        assert_eq!(
            detect_language(b"foo.hpp", LANG_ALL_MASK),
            Some(LangId::CppHeader)
        );
        assert_eq!(
            detect_language(b"foo.rs", LANG_ALL_MASK),
            Some(LangId::Rust)
        );
        assert_eq!(
            detect_language(b"foo.py", LANG_ALL_MASK),
            Some(LangId::Python)
        );
        assert_eq!(
            detect_language(b"foo.pl", LANG_ALL_MASK),
            Some(LangId::Perl)
        );
        assert_eq!(
            detect_language(b"foo.pm", LANG_ALL_MASK),
            Some(LangId::Perl)
        );
        assert_eq!(
            detect_language(b"foo.t", LANG_ALL_MASK),
            Some(LangId::Perl)
        );
        assert_eq!(
            detect_language(b"foo.go", LANG_ALL_MASK),
            Some(LangId::Go)
        );
        assert_eq!(
            detect_language(b"foo.zig", LANG_ALL_MASK),
            Some(LangId::Zig)
        );
        assert_eq!(
            detect_language(b"foo.zon", LANG_ALL_MASK),
            Some(LangId::Zig)
        );
        assert_eq!(
            detect_language(b"foo.odin", LANG_ALL_MASK),
            Some(LangId::Odin)
        );
        assert_eq!(
            detect_language(b"foo.js", LANG_ALL_MASK),
            Some(LangId::JavaScript)
        );
        assert_eq!(
            detect_language(b"foo.mjs", LANG_ALL_MASK),
            Some(LangId::JavaScript)
        );
        assert_eq!(
            detect_language(b"foo.cjs", LANG_ALL_MASK),
            Some(LangId::JavaScript)
        );
        assert_eq!(
            detect_language(b"foo.jsx", LANG_ALL_MASK),
            Some(LangId::JavaScript)
        );
        assert_eq!(
            detect_language(b"foo.ts", LANG_ALL_MASK),
            Some(LangId::TypeScript)
        );
        assert_eq!(
            detect_language(b"foo.mts", LANG_ALL_MASK),
            Some(LangId::TypeScript)
        );
        assert_eq!(
            detect_language(b"foo.cts", LANG_ALL_MASK),
            Some(LangId::TypeScript)
        );
        assert_eq!(
            detect_language(b"foo.tsx", LANG_ALL_MASK),
            Some(LangId::TypeScript)
        );
        assert_eq!(detect_language(b"foo.rb", LANG_ALL_MASK), Some(LangId::Ruby));
        assert_eq!(detect_language(b"foo.php", LANG_ALL_MASK), Some(LangId::Php));
        assert_eq!(
            detect_language(b"foo.phtml", LANG_ALL_MASK),
            Some(LangId::Php)
        );
        assert_eq!(
            detect_language(b"foo.swift", LANG_ALL_MASK),
            Some(LangId::Swift)
        );
        assert_eq!(
            detect_language(b"foo.kt", LANG_ALL_MASK),
            Some(LangId::Kotlin)
        );
        assert_eq!(
            detect_language(b"foo.kts", LANG_ALL_MASK),
            Some(LangId::Kotlin)
        );
        assert_eq!(
            detect_language(b"foo.sh", LANG_ALL_MASK),
            Some(LangId::Bash)
        );
        assert_eq!(
            detect_language(b"foo.bash", LANG_ALL_MASK),
            Some(LangId::Bash)
        );
        assert_eq!(
            detect_language(b"foo.sql", LANG_ALL_MASK),
            Some(LangId::Sql)
        );
        assert_eq!(
            detect_language(b"foo.dart", LANG_ALL_MASK),
            Some(LangId::Dart)
        );
        assert_eq!(
            detect_language(b"foo.scala", LANG_ALL_MASK),
            Some(LangId::Scala)
        );
        assert_eq!(
            detect_language(b"foo.sc", LANG_ALL_MASK),
            Some(LangId::Scala)
        );
        assert_eq!(
            detect_language(b"foo.hs", LANG_ALL_MASK),
            Some(LangId::Haskell)
        );
        assert_eq!(
            detect_language(b"foo.lhs", LANG_ALL_MASK),
            Some(LangId::Haskell)
        );
        assert_eq!(
            detect_language(b"foo.ml", LANG_ALL_MASK),
            Some(LangId::OCaml)
        );
        assert_eq!(
            detect_language(b"foo.mli", LANG_ALL_MASK),
            Some(LangId::OCaml)
        );
        assert_eq!(
            detect_language(b"foo.gleam", LANG_ALL_MASK),
            Some(LangId::Gleam)
        );
        assert_eq!(
            detect_language(b"foo.sol", LANG_ALL_MASK),
            Some(LangId::Solidity)
        );
        assert_eq!(
            detect_language(b"foo.fs", LANG_ALL_MASK),
            Some(LangId::FSharp)
        );
        assert_eq!(
            detect_language(b"foo.fsi", LANG_ALL_MASK),
            Some(LangId::FSharp)
        );
        assert_eq!(
            detect_language(b"foo.fsx", LANG_ALL_MASK),
            Some(LangId::FSharp)
        );
        assert_eq!(
            detect_language(b"foo.mojo", LANG_ALL_MASK),
            Some(LangId::Mojo)
        );
        assert_eq!(
            detect_language(b"foo.v", LANG_ALL_MASK),
            Some(LangId::Verilog)
        );
        assert_eq!(
            detect_language(b"foo.sv", LANG_ALL_MASK),
            Some(LangId::SystemVerilog)
        );
        assert_eq!(
            detect_language(b"foo.vh", LANG_ALL_MASK),
            Some(LangId::Verilog)
        );
        assert_eq!(
            detect_language(b"foo.svh", LANG_ALL_MASK),
            Some(LangId::SystemVerilog)
        );
        assert_eq!(
            detect_language(b"foo.cu", LANG_ALL_MASK),
            Some(LangId::Cuda)
        );
        assert_eq!(
            detect_language(b"foo.cuh", LANG_ALL_MASK),
            Some(LangId::Cuda)
        );
        assert_eq!(
            detect_language(b"foo.wgsl", LANG_ALL_MASK),
            Some(LangId::Wgsl)
        );
        assert_eq!(
            detect_language(b"foo.adb", LANG_ALL_MASK),
            Some(LangId::Ada)
        );
        assert_eq!(
            detect_language(b"foo.ads", LANG_ALL_MASK),
            Some(LangId::Ada)
        );
        assert_eq!(
            detect_language(b"foo.groovy", LANG_ALL_MASK),
            Some(LangId::Groovy)
        );
        assert_eq!(
            detect_language(b"foo.gvy", LANG_ALL_MASK),
            Some(LangId::Groovy)
        );
        assert_eq!(
            detect_language(b"foo.gradle", LANG_ALL_MASK),
            Some(LangId::Groovy)
        );
        assert_eq!(
            detect_language(b"foo.clj", LANG_ALL_MASK),
            Some(LangId::Clojure)
        );
        assert_eq!(
            detect_language(b"foo.cljs", LANG_ALL_MASK),
            Some(LangId::Clojure)
        );
        assert_eq!(
            detect_language(b"foo.cljc", LANG_ALL_MASK),
            Some(LangId::Clojure)
        );
        assert_eq!(
            detect_language(b"foo.edn", LANG_ALL_MASK),
            Some(LangId::Clojure)
        );
        assert_eq!(
            detect_language(b"foo.s", LANG_ALL_MASK),
            Some(LangId::Assembly)
        );
        assert_eq!(
            detect_language(b"foo.S", LANG_ALL_MASK),
            Some(LangId::Assembly)
        );
        assert_eq!(
            detect_language(b"foo.asm", LANG_ALL_MASK),
            Some(LangId::Assembly)
        );
        assert_eq!(
            detect_language(b"foo.tcl", LANG_ALL_MASK),
            Some(LangId::Tcl)
        );
        assert_eq!(
            detect_language(b"foo.scm", LANG_ALL_MASK),
            Some(LangId::Scheme)
        );
        assert_eq!(
            detect_language(b"foo.ss", LANG_ALL_MASK),
            Some(LangId::Scheme)
        );
        assert_eq!(
            detect_language(b"foo.rkt", LANG_ALL_MASK),
            Some(LangId::Racket)
        );
        assert_eq!(
            detect_language(b"foo.json", LANG_ALL_MASK),
            Some(LangId::Json)
        );
        assert_eq!(
            detect_language(b"foo.toml", LANG_ALL_MASK),
            Some(LangId::Toml)
        );
        assert_eq!(
            detect_language(b"foo.yaml", LANG_ALL_MASK),
            Some(LangId::Yaml)
        );
        assert_eq!(
            detect_language(b"foo.yml", LANG_ALL_MASK),
            Some(LangId::Yaml)
        );
        assert_eq!(
            detect_language(b"Dockerfile", LANG_ALL_MASK),
            Some(LangId::Dockerfile)
        );
        assert_eq!(
            detect_language(b"Dockerfile.build", LANG_ALL_MASK),
            Some(LangId::Dockerfile)
        );
        assert_eq!(
            detect_language(b"Makefile", LANG_ALL_MASK),
            Some(LangId::Makefile)
        );
        assert_eq!(
            detect_language(b"makefile", LANG_ALL_MASK),
            Some(LangId::Makefile)
        );
        assert_eq!(
            detect_language(b"foo.mk", LANG_ALL_MASK),
            Some(LangId::Makefile)
        );
        assert_eq!(
            detect_language(b"CMakeLists.txt", LANG_ALL_MASK),
            Some(LangId::CMake)
        );
        assert_eq!(
            detect_language(b"foo.cmake", LANG_ALL_MASK),
            Some(LangId::CMake)
        );
        assert_eq!(
            detect_language(b"foo.glsl", LANG_ALL_MASK),
            Some(LangId::Glsl)
        );
        assert_eq!(
            detect_language(b"foo.vert", LANG_ALL_MASK),
            Some(LangId::Glsl)
        );
        assert_eq!(
            detect_language(b"foo.frag", LANG_ALL_MASK),
            Some(LangId::Glsl)
        );
        assert_eq!(
            detect_language(b"foo.geom", LANG_ALL_MASK),
            Some(LangId::Glsl)
        );
        assert_eq!(
            detect_language(b"foo.comp", LANG_ALL_MASK),
            Some(LangId::Glsl)
        );
        assert_eq!(
            detect_language(b"foo.hlsl", LANG_ALL_MASK),
            Some(LangId::Hlsl)
        );
        assert_eq!(
            detect_language(b"foo.m", LANG_OBJECTIVEC_MASK),
            Some(LangId::ObjectiveC)
        );
        assert_eq!(
            detect_language(b"foo.m", LANG_MATLAB_MASK),
            Some(LangId::Matlab)
        );
        assert_eq!(
            detect_language(b"foo.mm", LANG_ALL_MASK),
            Some(LangId::ObjectiveCpp)
        );

        assert_eq!(detect_language(b"foo.c", LANG_C_MASK), Some(LangId::C));
        assert_eq!(detect_language(b"foo.h", LANG_CHEADER_MASK), Some(LangId::CHeader));
        assert_eq!(detect_language(b"foo.cpp", LANG_C_MASK), None);
        assert_eq!(detect_language(b"foo.hpp", LANG_C_MASK), None);
        assert_eq!(detect_language(b"foo.py", LANG_C_MASK), None);
        assert_eq!(detect_language(b"foo.pl", LANG_C_MASK), None);
        assert_eq!(detect_language(b"foo.go", LANG_C_MASK), None);

        assert_eq!(detect_language(b"foo.c", LANG_CPP_MASK), None);
        assert_eq!(detect_language(b"foo.h", LANG_CPPHEADER_MASK), Some(LangId::CppHeader));
        assert_eq!(detect_language(b"foo.H", LANG_CPPHEADER_MASK), Some(LangId::CppHeader));
        assert_eq!(
            detect_language(b"foo.cpp", LANG_CPP_MASK),
            Some(LangId::Cpp)
        );
        assert_eq!(
            detect_language(b"foo.hpp", LANG_CPPHEADER_MASK),
            Some(LangId::CppHeader)
        );
        assert_eq!(detect_language(b"foo.py", LANG_CPP_MASK), None);
        assert_eq!(detect_language(b"foo.pl", LANG_CPP_MASK), None);
        assert_eq!(detect_language(b"foo.go", LANG_CPP_MASK), None);

        assert_eq!(detect_language(b"foo.py", LANG_PYTHON_MASK), Some(LangId::Python));
        assert_eq!(detect_language(b"foo.c", LANG_PYTHON_MASK), None);

        assert_eq!(detect_language(b"foo.pl", LANG_PERL_MASK), Some(LangId::Perl));
        assert_eq!(detect_language(b"foo.pm", LANG_PERL_MASK), Some(LangId::Perl));
        assert_eq!(detect_language(b"foo.t", LANG_PERL_MASK), Some(LangId::Perl));
        assert_eq!(detect_language(b"foo.c", LANG_PERL_MASK), None);

        assert_eq!(detect_language(b"foo.go", LANG_GO_MASK), Some(LangId::Go));
        assert_eq!(detect_language(b"foo.c", LANG_GO_MASK), None);

        assert_eq!(detect_language(b"foo.zig", LANG_ZIG_MASK), Some(LangId::Zig));
        assert_eq!(detect_language(b"foo.zon", LANG_ZIG_MASK), Some(LangId::Zig));
        assert_eq!(detect_language(b"foo.c", LANG_ZIG_MASK), None);

        assert_eq!(detect_language(b"foo.odin", LANG_ODIN_MASK), Some(LangId::Odin));
        assert_eq!(detect_language(b"foo.c", LANG_ODIN_MASK), None);

        assert_eq!(detect_language(b"foo.c", LangMask::ZERO), None);
        assert_eq!(detect_language(b"foo.h", LangMask::ZERO), None);
        assert_eq!(detect_language(b"foo.cpp", LangMask::ZERO), None);

        assert_eq!(detect_shebang(b"#!/bin/bash\necho 1", LANG_ALL_MASK), Some(LangId::Bash));
        assert_eq!(detect_shebang(b"#!/bin/sh\necho 1", LANG_ALL_MASK), Some(LangId::Bash));
        assert_eq!(detect_shebang(b"#!/usr/bin/env python3\nprint(1)", LANG_ALL_MASK), Some(LangId::Python));
        assert_eq!(detect_shebang(b"#!/usr/bin/env -S python3.11\nprint(1)", LANG_ALL_MASK), Some(LangId::Python));
        assert_eq!(detect_shebang(b"#!/usr/bin/perl\nprint 1;", LANG_ALL_MASK), Some(LangId::Perl));
        assert_eq!(detect_shebang(b"#!/usr/bin/ruby\nputs 1", LANG_ALL_MASK), Some(LangId::Ruby));
        assert_eq!(detect_shebang(b"#!/usr/bin/fish\necho 1", LANG_ALL_MASK), Some(LangId::Fish));
        assert_eq!(detect_shebang(b"#!/usr/bin/awk -f\nBEGIN{}", LANG_ALL_MASK), Some(LangId::Awk));
        assert_eq!(detect_shebang(b"#!/usr/bin/tclsh\nputs 1", LANG_ALL_MASK), Some(LangId::Tcl));
        assert_eq!(detect_shebang(b"#!/usr/bin/env node\nconsole.log(1)", LANG_ALL_MASK), Some(LangId::JavaScript));
        assert_eq!(detect_shebang(b"#!/usr/bin/crystal\nputs 1", LANG_ALL_MASK), Some(LangId::Crystal));
        assert_eq!(detect_shebang(b"hello world\n", LANG_ALL_MASK), None);
        assert_eq!(detect_shebang(b"#!", LANG_ALL_MASK), None);
        assert_eq!(detect_shebang(b"#!/bin/bash", LANG_PYTHON_MASK), None);

        assert_eq!(detect_language(b"foo.v", LANG_ALL_MASK), Some(LangId::Verilog));
        assert_eq!(detect_language(b"foo.v", LANG_V_MASK), Some(LangId::V));
        assert_eq!(detect_language(b"foo.vsh", LANG_ALL_MASK), Some(LangId::V));
        assert_eq!(detect_language(b"foo.lisp", LANG_ALL_MASK), Some(LangId::CommonLisp));
        assert_eq!(detect_language(b"foo.lsp", LANG_ALL_MASK), Some(LangId::CommonLisp));
        assert_eq!(detect_language(b"foo.cl", LANG_ALL_MASK), Some(LangId::CommonLisp));
        assert_eq!(detect_language(b"foo.pas", LANG_ALL_MASK), Some(LangId::Pascal));
        assert_eq!(detect_language(b"foo.pp", LANG_ALL_MASK), Some(LangId::Pascal));
        assert_eq!(detect_language(b"foo.inc", LANG_ALL_MASK), None);
        assert_eq!(detect_language(b"foo.ps1", LANG_ALL_MASK), Some(LangId::PowerShell));
        assert_eq!(detect_language(b"foo.psm1", LANG_ALL_MASK), Some(LangId::PowerShell));
        assert_eq!(detect_language(b"foo.psd1", LANG_ALL_MASK), Some(LangId::PowerShell));
        assert_eq!(detect_language(b"foo.fish", LANG_ALL_MASK), Some(LangId::Fish));
        assert_eq!(detect_language(b"foo.awk", LANG_ALL_MASK), Some(LangId::Awk));
        assert_eq!(detect_language(b"foo.ha", LANG_ALL_MASK), Some(LangId::Hare));
        assert_eq!(detect_language(b"foo.html", LANG_ALL_MASK), Some(LangId::Html));
        assert_eq!(detect_language(b"foo.htm", LANG_ALL_MASK), Some(LangId::Html));
        assert_eq!(detect_language(b"foo.xhtml", LANG_ALL_MASK), Some(LangId::Html));
        assert_eq!(detect_language(b"foo.xml", LANG_ALL_MASK), Some(LangId::Xml));
        assert_eq!(detect_language(b"foo.svg", LANG_ALL_MASK), None);
        assert_eq!(detect_language(b"foo.css", LANG_ALL_MASK), Some(LangId::Css));
        assert_eq!(detect_language(b"foo.scss", LANG_ALL_MASK), Some(LangId::Sass));
        assert_eq!(detect_language(b"foo.sass", LANG_ALL_MASK), Some(LangId::Sass));
        assert_eq!(detect_language(b"foo.less", LANG_ALL_MASK), Some(LangId::Less));
        assert_eq!(detect_language(b"foo.less", LANG_CSS_MASK), Some(LangId::Css));
        assert_eq!(detect_language(b"foo.nix", LANG_ALL_MASK), Some(LangId::Nix));
        assert_eq!(detect_language(b"foo.tf", LANG_ALL_MASK), Some(LangId::Hcl));
        assert_eq!(detect_language(b"foo.tfvars", LANG_ALL_MASK), Some(LangId::Hcl));
        assert_eq!(detect_language(b"foo.hcl", LANG_ALL_MASK), Some(LangId::Hcl));
        assert_eq!(detect_language(b"foo.ll", LANG_ALL_MASK), Some(LangId::Llvm));
        assert_eq!(detect_language(b"foo.wat", LANG_ALL_MASK), Some(LangId::Wat));
        assert_eq!(detect_language(b"foo.wast", LANG_ALL_MASK), Some(LangId::Wat));
        assert_eq!(detect_language(b"foo.tex", LANG_ALL_MASK), Some(LangId::Tex));
        assert_eq!(detect_language(b"foo.sty", LANG_ALL_MASK), Some(LangId::Tex));
        assert_eq!(detect_language(b"foo.cls", LANG_ALL_MASK), Some(LangId::Tex));
        assert_eq!(detect_language(b"foo.gql", LANG_ALL_MASK), Some(LangId::Graphql));
        assert_eq!(detect_language(b"foo.graphql", LANG_ALL_MASK), Some(LangId::Graphql));
        assert_eq!(detect_language(b"foo.proto", LANG_ALL_MASK), Some(LangId::Protobuf));
        assert_eq!(detect_language(b"foo.cbl", LANG_ALL_MASK), Some(LangId::Cobol));
        assert_eq!(detect_language(b"foo.cob", LANG_ALL_MASK), Some(LangId::Cobol));
        assert_eq!(detect_language(b"foo.cpy", LANG_ALL_MASK), Some(LangId::Cobol));
        assert_eq!(detect_language(b"foo.vhd", LANG_ALL_MASK), Some(LangId::Vhdl));
        assert_eq!(detect_language(b"foo.vhdl", LANG_ALL_MASK), Some(LangId::Vhdl));
        assert_eq!(detect_language(b"foo.cr", LANG_ALL_MASK), Some(LangId::Crystal));
        assert_eq!(detect_language(b"foo.vala", LANG_ALL_MASK), Some(LangId::Vala));
        assert_eq!(detect_language(b"foo.vapi", LANG_ALL_MASK), Some(LangId::Vala));
        assert_eq!(detect_language(b"foo.chpl", LANG_ALL_MASK), Some(LangId::Chapel));
        assert_eq!(detect_language(b"foo.pony", LANG_ALL_MASK), Some(LangId::Pony));
        assert_eq!(detect_language(b"foo.bal", LANG_ALL_MASK), Some(LangId::Ballerina));
        assert_eq!(detect_language(b"foo.coffee", LANG_ALL_MASK), Some(LangId::CoffeeScript));
        assert_eq!(detect_language(b"foo.cson", LANG_ALL_MASK), Some(LangId::CoffeeScript));
        assert_eq!(detect_language(b"foo.vim", LANG_ALL_MASK), Some(LangId::VimScript));
        assert_eq!(detect_language(b"foo.bat", LANG_ALL_MASK), Some(LangId::Batch));
        assert_eq!(detect_language(b"foo.cmd", LANG_ALL_MASK), Some(LangId::Batch));
        assert_eq!(detect_language(b"foo.hx", LANG_ALL_MASK), Some(LangId::Haxe));
        assert_eq!(detect_language(b"foo.qml", LANG_ALL_MASK), Some(LangId::Qml));
        assert_eq!(detect_language(b"foo.ron", LANG_ALL_MASK), Some(LangId::Ron));
        assert_eq!(detect_language(b"foo.thrift", LANG_ALL_MASK), Some(LangId::Thrift));
        assert_eq!(detect_language(b"foo.prisma", LANG_ALL_MASK), Some(LangId::Prisma));
        assert_eq!(detect_language(b"foo.kdl", LANG_ALL_MASK), Some(LangId::Kdl));
        assert_eq!(detect_language(b"foo.capnp", LANG_ALL_MASK), Some(LangId::CapnProto));
        assert_eq!(detect_language(b"foo.cue", LANG_ALL_MASK), Some(LangId::Cue));
        assert_eq!(detect_language(b"foo.jsonnet", LANG_ALL_MASK), Some(LangId::Jsonnet));
        assert_eq!(detect_language(b"foo.libsonnet", LANG_ALL_MASK), Some(LangId::Jsonnet));
        assert_eq!(detect_language(b"foo.dhall", LANG_ALL_MASK), Some(LangId::Dhall));
        assert_eq!(detect_language(b"foo.ncl", LANG_ALL_MASK), Some(LangId::Nickel));
        assert_eq!(detect_language(b"foo.bicep", LANG_ALL_MASK), Some(LangId::Bicep));
        assert_eq!(detect_language(b"foo.wit", LANG_ALL_MASK), Some(LangId::Wit));
        assert_eq!(detect_language(b"foo.move", LANG_ALL_MASK), Some(LangId::Move));
        assert_eq!(detect_language(b"foo.cairo", LANG_ALL_MASK), Some(LangId::Cairo));
        assert_eq!(detect_language(b"foo.vy", LANG_ALL_MASK), Some(LangId::Vyper));
        assert_eq!(detect_language(b"foo.fnl", LANG_ALL_MASK), Some(LangId::Fennel));
        assert_eq!(detect_language(b"foo.hy", LANG_ALL_MASK), Some(LangId::Hy));
        assert_eq!(detect_language(b"foo.el", LANG_ALL_MASK), Some(LangId::EmacsLisp));
        assert_eq!(detect_language(b"foo.raku", LANG_ALL_MASK), Some(LangId::Raku));
        assert_eq!(detect_language(b"foo.rakumod", LANG_ALL_MASK), Some(LangId::Raku));
        assert_eq!(detect_language(b"foo.fth", LANG_ALL_MASK), Some(LangId::Forth));
        assert_eq!(detect_language(b"foo.4th", LANG_ALL_MASK), Some(LangId::Forth));
        assert_eq!(detect_language(b"foo.st", LANG_ALL_MASK), Some(LangId::Smalltalk));
        assert_eq!(detect_language(b"foo.wren", LANG_ALL_MASK), Some(LangId::Wren));
        assert_eq!(detect_language(b"foo.fbs", LANG_ALL_MASK), Some(LangId::FlatBuffers));
        assert_eq!(detect_language(b"foo.smithy", LANG_ALL_MASK), Some(LangId::Smithy));
        assert_eq!(detect_language(b"foo.janet", LANG_ALL_MASK), Some(LangId::Janet));
        assert_eq!(detect_language(b"foo.idr", LANG_ALL_MASK), Some(LangId::Idris));
        assert_eq!(detect_language(b"foo.mo", LANG_ALL_MASK), Some(LangId::Modelica));
        assert_eq!(detect_language(b"foo.stan", LANG_ALL_MASK), Some(LangId::Stan));
        assert_eq!(detect_language(b"foo.shen", LANG_ALL_MASK), Some(LangId::Shen));
        assert_eq!(detect_language(b"foo.fir", LANG_ALL_MASK), Some(LangId::Firrtl));
        assert_eq!(detect_language(b"foo.abap", LANG_ALL_MASK), Some(LangId::Abap));
        assert_eq!(detect_language(b"foo.do", LANG_ALL_MASK), Some(LangId::Stata));
        assert_eq!(detect_language(b"foo.ado", LANG_ALL_MASK), Some(LangId::Stata));
        assert_eq!(detect_language(b"foo.gd", LANG_ALL_MASK), Some(LangId::GDScript));
        assert_eq!(detect_language(b"foo.pro", LANG_ALL_MASK), Some(LangId::Prolog));
        assert_eq!(detect_language(b"foo.prolog", LANG_ALL_MASK), Some(LangId::Prolog));
        assert_eq!(detect_language(b"foo.agda", LANG_ALL_MASK), Some(LangId::Agda));
        assert_eq!(detect_language(b"foo.lagda", LANG_ALL_MASK), Some(LangId::Agda));
        assert_eq!(detect_language(b"foo.cl", LANG_OPENCL_MASK), Some(LangId::OpenCL));
        assert_eq!(detect_language(b"foo.opencl", LANG_ALL_MASK), Some(LangId::OpenCL));
        assert_eq!(detect_language(b"foo.ocl", LANG_ALL_MASK), Some(LangId::OpenCL));
        assert_eq!(detect_language(b"foo.ps", LANG_ALL_MASK), Some(LangId::PostScript));
        assert_eq!(detect_language(b"foo.eps", LANG_ALL_MASK), Some(LangId::PostScript));
        assert_eq!(detect_language(b"foo.gr", LANG_ALL_MASK), Some(LangId::Grain));
        assert_eq!(detect_language(b"foo.prql", LANG_ALL_MASK), Some(LangId::Prql));
        assert_eq!(detect_language(b"foo.q", LANG_ALL_MASK), Some(LangId::Q));
        assert_eq!(detect_language(b"foo.slang", LANG_ALL_MASK), Some(LangId::Slang));
        assert_eq!(detect_language(b"foo.au3", LANG_ALL_MASK), Some(LangId::AutoIt));
        assert_eq!(detect_language(b"foo.lean", LANG_ALL_MASK), Some(LangId::Lean));
        assert_eq!(detect_language(b"foo.ua", LANG_ALL_MASK), Some(LangId::Uiua));
        assert_eq!(detect_language(b"foo.bqn", LANG_ALL_MASK), Some(LangId::Bqn));
        assert_eq!(detect_language(b"foo.cyp", LANG_ALL_MASK), Some(LangId::Cypher));
        assert_eq!(detect_language(b"foo.cypher", LANG_ALL_MASK), Some(LangId::Cypher));
        assert_eq!(detect_language(b"foo.feature", LANG_ALL_MASK), Some(LangId::Gherkin));
        assert_eq!(detect_language(b"foo.e", LANG_ALL_MASK), Some(LangId::Eiffel));
        assert_eq!(detect_language(b"foo.scd", LANG_ALL_MASK), Some(LangId::SuperCollider));
        assert_eq!(detect_language(b"foo.red", LANG_ALL_MASK), Some(LangId::Red));
        assert_eq!(detect_language(b"foo.reds", LANG_ALL_MASK), Some(LangId::Red));
        assert_eq!(detect_language(b"foo.kk", LANG_ALL_MASK), Some(LangId::Koka));
        assert_eq!(detect_language(b"foo.koka", LANG_ALL_MASK), Some(LangId::Koka));
        assert_eq!(detect_language(b"foo.bsv", LANG_ALL_MASK), Some(LangId::Bluespec));
        assert_eq!(detect_language(b"foo.mod", LANG_ALL_MASK), Some(LangId::Modula2));
        assert_eq!(detect_language(b"foo.m2", LANG_ALL_MASK), Some(LangId::Modula2));
        assert_eq!(detect_language(b"foo.rex", LANG_ALL_MASK), Some(LangId::Rexx));
        assert_eq!(detect_language(b"foo.rexx", LANG_ALL_MASK), Some(LangId::Rexx));
        assert_eq!(detect_language(b"foo.reb", LANG_ALL_MASK), Some(LangId::Rebol));
        assert_eq!(detect_language(b"foo.factor", LANG_ALL_MASK), Some(LangId::Factor));
        assert_eq!(detect_language(b"foo.lgt", LANG_ALL_MASK), Some(LangId::Logtalk));
        assert_eq!(detect_language(b"foo.logtalk", LANG_ALL_MASK), Some(LangId::Logtalk));
        assert_eq!(detect_language(b"foo.rq", LANG_ALL_MASK), Some(LangId::Sparql));
        assert_eq!(detect_language(b"foo.sparql", LANG_ALL_MASK), Some(LangId::Sparql));
        assert_eq!(detect_language(b"foo.ck", LANG_ALL_MASK), Some(LangId::Chuck));
        assert_eq!(detect_language(b"foo.io", LANG_ALL_MASK), Some(LangId::Io));
        assert_eq!(detect_language(b"foo.pike", LANG_ALL_MASK), Some(LangId::Pike));
        assert_eq!(detect_language(b"foo.pmod", LANG_ALL_MASK), Some(LangId::Pike));
        assert_eq!(detect_language(b"foo.dyl", LANG_ALL_MASK), Some(LangId::Dylan));
        assert_eq!(detect_language(b"foo.dylan", LANG_ALL_MASK), Some(LangId::Dylan));
        assert_eq!(detect_language(b"foo.scad", LANG_ALL_MASK), Some(LangId::OpenSCAD));
        assert_eq!(detect_language(b"foo.p4", LANG_ALL_MASK), Some(LangId::P4));
        assert_eq!(detect_language(b"foo.als", LANG_ALL_MASK), Some(LangId::Alloy));
        assert_eq!(detect_language(b"foo.scpt", LANG_ALL_MASK), Some(LangId::AppleScript));
        assert_eq!(detect_language(b"foo.applescript", LANG_ALL_MASK), Some(LangId::AppleScript));
        assert_eq!(detect_language(b"foo.carp", LANG_ALL_MASK), Some(LangId::Carp));
        assert_eq!(detect_language(b"foo.ls", LANG_ALL_MASK), Some(LangId::LiveScript));
        assert_eq!(detect_language(b"foo.moon", LANG_ALL_MASK), Some(LangId::MoonScript));
        assert_eq!(detect_language(b"foo.m3", LANG_ALL_MASK), Some(LangId::Modula3));
        assert_eq!(detect_language(b"foo.i3", LANG_ALL_MASK), Some(LangId::Modula3));
        assert_eq!(detect_language(b"foo.obn", LANG_ALL_MASK), Some(LangId::Oberon));
        assert_eq!(detect_language(b"foo.oberon", LANG_ALL_MASK), Some(LangId::Oberon));
        assert_eq!(detect_language(b"foo.icl", LANG_ALL_MASK), Some(LangId::Clean));
        assert_eq!(detect_language(b"foo.dcl", LANG_ALL_MASK), Some(LangId::Clean));
        assert_eq!(detect_language(b"os.hc", LANG_ALL_MASK), Some(LangId::HolyC));
        assert_eq!(detect_language(b"token.clar", LANG_ALL_MASK), Some(LangId::Clarity));
        assert_eq!(detect_language(b"gamemode.pwn", LANG_ALL_MASK), Some(LangId::Pawn));
        assert_eq!(detect_language(b"game.bmx", LANG_ALL_MASK), Some(LangId::BlitzMax));
        assert_eq!(detect_language(b"game.bb", LANG_ALL_MASK), Some(LangId::BlitzMax));
        assert_eq!(detect_language(b"diagram.asy", LANG_ALL_MASK), Some(LangId::Asymptote));
        assert_eq!(detect_language(b"graph.gp", LANG_ALL_MASK), Some(LangId::Gnuplot));
        assert_eq!(detect_language(b"graph.gnuplot", LANG_ALL_MASK), Some(LangId::Gnuplot));
        assert_eq!(detect_language(b"sketch.pde", LANG_ALL_MASK), Some(LangId::Processing));
        assert_eq!(detect_language(b"ir.mlir", LANG_ALL_MASK), Some(LangId::Mlir));
        assert_eq!(detect_language(b"rule.txl", LANG_ALL_MASK), Some(LangId::Txl));
        assert_eq!(detect_language(b"coin.pact", LANG_ALL_MASK), Some(LangId::Pact));
        assert_eq!(detect_language(b"sketch.ino", LANG_ALL_MASK), Some(LangId::Arduino));
        assert_eq!(detect_language(b"macro.vba", LANG_ALL_MASK), Some(LangId::Vba));
        assert_eq!(detect_language(b"mod.ceylon", LANG_ALL_MASK), Some(LangId::Ceylon));
        assert_eq!(detect_language(b"script.fan", LANG_ALL_MASK), Some(LangId::Fantom));
        assert_eq!(detect_language(b"gen.xtend", LANG_ALL_MASK), Some(LangId::Xtend));
        assert_eq!(detect_language(b"grammar.abnf", LANG_ALL_MASK), Some(LangId::Abnf));
        assert_eq!(detect_language(b"page.al", LANG_ALL_MASK), Some(LangId::Al));
        assert_eq!(detect_language(b"calc.ijs", LANG_ALL_MASK), Some(LangId::JLang));
        assert_eq!(detect_language(b"circuit.cir", LANG_ALL_MASK), Some(LangId::Spice));
        assert_eq!(detect_language(b"prog.dats", LANG_ALL_MASK), Some(LangId::Ats));
    }

    fn assert_keyword_sum_and_metrics(lang: LangId, stats: &LangStats, slice: &[u8]) {
        let lines = stats.lines(lang);
        let code = stats.code_lines(lang);
        let comm = stats.comment_lines(lang);
        let blnk = stats.blank_lines(lang);
        let expected_lines = count_newlines_avx2(slice) as i64
            + i64::from(slice.last().is_some_and(|&b| b != b'\n'));
        assert_eq!(
            lines,
            code + comm + blnk,
            "lang {:?} len {}: lines={lines}, code={code}, comm={comm}, blnk={blnk}",
            lang,
            slice.len()
        );
        assert_eq!(
            lines,
            expected_lines,
            "lang {:?} len {}: lines={lines} != expected={expected_lines}",
            lang,
            slice.len()
        );
        let kw_sum: i64 = stats.keyword_counts(lang).iter().copied().sum();
        assert_eq!(stats.total_keywords(lang), kw_sum, "lang {:?} kw sum", lang);
        if slice.last().is_some_and(|&b| b != b'\n') {
            let mut with_nl = Vec::with_capacity(slice.len() + 1);
            with_nl.extend_from_slice(slice);
            with_nl.push(b'\n');
            let mut stats_nl = LangStats::default();
            parse_into(lang, &with_nl, &mut stats_nl);
            assert_eq!(
                lines,
                stats_nl.lines(lang),
                "lang {:?} +nl lines {:?}",
                lang,
                String::from_utf8_lossy(slice)
            );
            assert_eq!(
                code,
                stats_nl.code_lines(lang),
                "lang {:?} +nl code {:?}",
                lang,
                String::from_utf8_lossy(slice)
            );
            assert_eq!(
                comm,
                stats_nl.comment_lines(lang),
                "lang {:?} +nl comm {:?}",
                lang,
                String::from_utf8_lossy(slice)
            );
            assert_eq!(
                blnk,
                stats_nl.blank_lines(lang),
                "lang {:?} +nl blnk {:?}",
                lang,
                String::from_utf8_lossy(slice)
            );
        }
    }

    #[test]
    fn test_avx2_scalar_parity_0_to_100() {
        for total_len in 0..=100usize {
            let empty_buf = vec![b'a'; total_len];
            assert_eq!(
                count_newlines_avx2(&empty_buf),
                empty_buf.iter().filter(|&&b| b == b'\n').count()
            );
            assert_eq!(find_byte_avx2(&empty_buf, b'!'), None);
            assert_eq!(find_star_slash(&empty_buf), None);
            assert_eq!(skip_ident_cont_avx2(&empty_buf, 0), total_len);
            assert_eq!(skip_js_ident_cont_avx2(&empty_buf, 0), total_len);

            let mut alt_nl = vec![b'x'; total_len];
            for idx in (0..total_len).step_by(3) {
                alt_nl[idx] = b'\n';
            }
            assert_eq!(
                count_newlines_avx2(&alt_nl),
                alt_nl.iter().filter(|&&b| b == b'\n').count()
            );

            for pos in 0..total_len {
                let mut byte_buf = vec![b'.'; total_len];
                byte_buf[pos] = b'!';
                assert_eq!(
                    find_byte_avx2(&byte_buf, b'!'),
                    byte_buf.iter().position(|&b| b == b'!')
                );

                let mut id_buf = vec![b'a'; total_len];
                id_buf[pos] = b'-';
                let scalar_id = id_buf
                    .iter()
                    .position(|&b| IDENT_CONT[b as usize] == 0)
                    .unwrap_or(total_len);
                assert_eq!(skip_ident_cont_avx2(&id_buf, 0), scalar_id);

                id_buf[pos] = b'$';
                let scalar_js_no_stop = id_buf
                    .iter()
                    .position(|&b| JS_IDENT_CONT[b as usize] == 0)
                    .unwrap_or(total_len);
                assert_eq!(skip_js_ident_cont_avx2(&id_buf, 0), scalar_js_no_stop);
            }

            if total_len >= 2 {
                for pos in 0..total_len - 1 {
                    let mut ss_buf = vec![b'.'; total_len];
                    ss_buf[pos] = b'*';
                    ss_buf[pos + 1] = b'/';
                    assert_eq!(
                        find_star_slash(&ss_buf),
                        ss_buf.windows(2).position(|w| w == b"*/")
                    );
                }
            }
        }
    }

    #[test]
    fn test_all_languages_compile_time_and_simd_invariants() {
        for b in 0..=255u8 {
            for pos in [0, 1, 15, 16, 19, 31, 32, 33] {
                let mut block = [b'a'; 64];
                block[pos] = b;
                let id_pos = skip_ident_cont_avx2(&block, 0);
                if IDENT_CONT[b as usize] == 0 {
                    assert_eq!(id_pos, pos);
                } else {
                    assert_eq!(id_pos, block.len());
                }

                let js_id_pos = skip_js_ident_cont_avx2(&block, 0);
                if JS_IDENT_CONT[b as usize] == 0 {
                    assert_eq!(js_id_pos, pos);
                } else {
                    assert_eq!(js_id_pos, block.len());
                }
            }
        }

        for lang in ALL_LANGS {
            let names = LangStats::keyword_names(lang);
            let lens = LangStats::keyword_lens(lang);
            let (min_len, max_len) = LangStats::kw_min_max(lang);
            let (token_kind, token_lut_lo) = LangStats::token_kind_and_lut(lang);

            assert_eq!(names.len(), lens.len());
            assert!(min_len >= 2 && min_len <= max_len && max_len <= 16);

            for &alias in lang.flag_aliases() {
                assert_eq!(
                    LangId::from_flag(alias.as_bytes()),
                    Some(lang),
                    "flag alias {} for {:?} failed to resolve",
                    alias,
                    lang
                );
            }

            let actual_min = names.iter().map(|s| s.len()).min().unwrap();
            let actual_max = names.iter().map(|s| s.len()).max().unwrap();
            assert_eq!(min_len, actual_min);
            assert_eq!(max_len, actual_max);

            for total_len in 0..=100usize {
                let filler = vec![b' '; total_len];
                let scalar_end = (0..total_len)
                    .find(|&idx| token_kind[filler[idx] as usize] > TOK_CODE || filler[idx] == b'\n')
                    .unwrap_or(total_len);
                assert_eq!(
                    skip_non_tokens_with_lut_avx2(&filler, 0, token_kind, token_lut_lo),
                    scalar_end,
                    "lang {:?} filler len {}",
                    lang,
                    total_len
                );
                if total_len > 0 {
                    for hit in [0, total_len / 2, total_len - 1] {
                        let mut buf = vec![b' '; total_len];
                        buf[hit] = b'\n';
                        let scalar_hit = (0..total_len)
                            .find(|&idx| token_kind[buf[idx] as usize] > TOK_CODE || buf[idx] == b'\n')
                            .unwrap_or(total_len);
                        assert_eq!(
                            skip_non_tokens_with_lut_avx2(&buf, 0, token_kind, token_lut_lo),
                            scalar_hit,
                            "lang {:?} len {} hit {}",
                            lang,
                            total_len,
                            hit
                        );
                    }
                }
            }

            for b in 0..=255u8 {
                for pos in [0, 1, 15, 16, 19, 31, 32, 33] {
                    let mut block = [b' '; 64];
                    block[pos] = b;
                    let skipped =
                        skip_non_tokens_with_lut_avx2(&block, 0, token_kind, token_lut_lo);
                    if token_kind[b as usize] > TOK_CODE || b == b'\n' {
                        assert_eq!(skipped, pos, "lang {:?} byte {}", lang, b);
                    } else {
                        assert_eq!(skipped, block.len(), "lang {:?} byte {}", lang, b);
                    }
                }
            }

            for (i, &kw) in names.iter().enumerate() {
                assert_eq!(kw.len(), lens[i] as usize);
                for (j, &other) in names.iter().enumerate() {
                    if i != j {
                        assert_ne!(kw, other);
                    }
                }

                let mut avx_src = Vec::with_capacity(64);
                avx_src.extend_from_slice(b"0                                    ");
                avx_src.extend_from_slice(kw.as_bytes());
                avx_src.push(b'\n');

                let mut stats = LangStats::default();
                parse_into(lang, &avx_src, &mut stats);
                assert_keyword_sum_and_metrics(lang, &stats, &avx_src);
                assert_eq!(stats.total_keywords(lang), 1, "lang {:?} kw {}", lang, kw);
                assert_eq!(
                    stats.keyword_counts(lang)[i],
                    1,
                    "lang {:?} kw {}",
                    lang,
                    kw
                );
                assert_eq!(stats.code_lines(lang), 1);

                let mut prefixed = Vec::with_capacity(64);
                prefixed.extend_from_slice(b"0                                    _");
                prefixed.extend_from_slice(kw.as_bytes());
                prefixed.push(b'_');
                prefixed.push(b'\n');

                let mut stats2 = LangStats::default();
                parse_into(lang, &prefixed, &mut stats2);
                assert_keyword_sum_and_metrics(lang, &stats2, &prefixed);
                assert_eq!(stats2.total_keywords(lang), 0, "lang {:?} kw {}", lang, kw);

                for prefix in [b"".as_slice(), b"  ".as_slice()] {
                    let mut start_src = Vec::with_capacity(kw.len() + prefix.len() + 1);
                    start_src.extend_from_slice(prefix);
                    start_src.extend_from_slice(kw.as_bytes());
                    start_src.push(b'\n');

                    let mut stats_start = LangStats::default();
                    parse_into(lang, &start_src, &mut stats_start);
                    assert_keyword_sum_and_metrics(lang, &stats_start, &start_src);
                    assert_eq!(
                        stats_start.total_keywords(lang),
                        1,
                        "line-start lang {:?} prefix {:?} kw {}",
                        lang,
                        prefix,
                        kw
                    );
                    assert_eq!(
                        stats_start.keyword_counts(lang)[i],
                        1,
                        "line-start lang {:?} prefix {:?} kw {}",
                        lang,
                        prefix,
                        kw
                    );
                    assert_eq!(
                        stats_start.code_lines(lang),
                        1,
                        "line-start lang {:?} prefix {:?} kw {}",
                        lang,
                        prefix,
                        kw
                    );
                }
            }
        }
    }

    #[test]
    fn test_all_languages_truncation_no_panic_and_empty_inputs() {
        for lang in ALL_LANGS {
            let mut empty_stats = LangStats::default();
            parse_into(lang, b"", &mut empty_stats);
            assert_eq!(empty_stats.lines(lang), 0);
            assert_eq!(empty_stats.code_lines(lang), 0);
            assert_eq!(empty_stats.comment_lines(lang), 0);
            assert_eq!(empty_stats.blank_lines(lang), 0);
            assert_eq!(empty_stats.total_keywords(lang), 0);

            for ws in [b"   ".as_slice(), b"\t\t".as_slice(), b"\n".as_slice(), b"  \n  \n\t\n".as_slice(), b"\r\n\r\n".as_slice()] {
                let mut ws_stats = LangStats::default();
                parse_into(lang, ws, &mut ws_stats);
                assert_keyword_sum_and_metrics(lang, &ws_stats, ws);
                assert_eq!(ws_stats.code_lines(lang), 0, "lang {:?}", lang);
                assert_eq!(ws_stats.comment_lines(lang), 0, "lang {:?}", lang);
                assert_eq!(ws_stats.total_keywords(lang), 0, "lang {:?}", lang);
            }

            let cmt: &str = match lang {
                LangId::Python
                | LangId::Perl
                | LangId::Ruby
                | LangId::Bash
                | LangId::Nim
                | LangId::Elixir
                | LangId::Julia
                | LangId::R
                | LangId::Mojo
                | LangId::Tcl
                | LangId::Toml
                | LangId::Yaml
                | LangId::Dockerfile
                | LangId::Makefile
                | LangId::CMake
                | LangId::Fish
                | LangId::Awk
                | LangId::PowerShell
                | LangId::Graphql
                | LangId::Nix
                | LangId::Hcl
                | LangId::Meson
                | LangId::Starlark
                | LangId::Justfile
                | LangId::Crystal
                | LangId::CoffeeScript
                | LangId::CapnProto
                | LangId::Nickel => "#",
                LangId::Lua
                | LangId::Sql
                | LangId::Haskell
                | LangId::Ada
                | LangId::Vhdl
                | LangId::Elm
                | LangId::PureScript
                | LangId::Dhall => "--",
                LangId::OCaml | LangId::Sml | LangId::Modula2 | LangId::Modula3 | LangId::Oberon => "(*",
                LangId::Fortran | LangId::Factor => "!",
                LangId::Erlang | LangId::Matlab | LangId::Tex => "%",
                LangId::Clojure
                | LangId::Scheme
                | LangId::Assembly
                | LangId::CommonLisp
                | LangId::Llvm
                | LangId::Racket
                | LangId::AutoHotkey => ";",
                LangId::Wat => ";;",
                LangId::Cobol => "*>",
                LangId::Html | LangId::Xml => "<!--",
                LangId::Json => "",
                LangId::VimScript => "\"",
                LangId::Batch => "::",
                _ => "//",
            };

            let block_open = match lang {
                LangId::Haskell | LangId::Elm | LangId::PureScript | LangId::Dhall => "{-",
                LangId::OCaml | LangId::FSharp | LangId::Pascal | LangId::Sml => "(*",
                LangId::Racket => "#|",
                LangId::Svelte | LangId::Vue | LangId::Astro => "<!--",
                LangId::Lua => "--[[",
                LangId::Scheme | LangId::CommonLisp => "#|",
                LangId::Wat => "(;",
                LangId::Html | LangId::Xml => "<!--",
                LangId::PowerShell => "<#",
                LangId::Nim => "#[",
                LangId::Julia => "#=",
                LangId::Matlab => "%{",
                LangId::CoffeeScript => "###",
                LangId::Fortran
                | LangId::Bash
                | LangId::Elixir
                | LangId::Erlang
                | LangId::R
                | LangId::Python
                | LangId::Ruby
                | LangId::Mojo
                | LangId::Ada
                | LangId::Clojure
                | LangId::Tcl
                | LangId::Json
                | LangId::Toml
                | LangId::Yaml
                | LangId::Dockerfile
                | LangId::Makefile
                | LangId::CMake
                | LangId::Fish
                | LangId::Awk
                | LangId::Cobol
                | LangId::Vhdl
                | LangId::Llvm
                | LangId::Tex
                | LangId::Meson
                | LangId::Starlark
                | LangId::Justfile
                | LangId::Crystal
                | LangId::Ballerina
                | LangId::VimScript
                | LangId::Batch
                | LangId::Prisma
                | LangId::CapnProto
                | LangId::Cue
                | LangId::Nickel => "",
                _ => "/*",
            };
            let block_close = match lang {
                LangId::Haskell | LangId::Elm | LangId::PureScript | LangId::Dhall => "-}",
                LangId::OCaml | LangId::FSharp | LangId::Pascal | LangId::Sml => "*)",
                LangId::Racket => "|#",
                LangId::Svelte | LangId::Vue | LangId::Astro => "-->",
                LangId::Lua => "]]",
                LangId::Scheme | LangId::CommonLisp => "|#",
                LangId::Wat => ";)",
                LangId::Html | LangId::Xml => "-->",
                LangId::PowerShell => "#>",
                LangId::Nim => "]#",
                LangId::Julia => "=#",
                LangId::Matlab => "%}",
                LangId::CoffeeScript => "###",
                LangId::Fortran
                | LangId::Bash
                | LangId::Elixir
                | LangId::Erlang
                | LangId::R
                | LangId::Python
                | LangId::Ruby
                | LangId::Mojo
                | LangId::Ada
                | LangId::Clojure
                | LangId::Tcl
                | LangId::Json
                | LangId::Toml
                | LangId::Yaml
                | LangId::Dockerfile
                | LangId::Makefile
                | LangId::CMake
                | LangId::Fish
                | LangId::Awk
                | LangId::Cobol
                | LangId::Vhdl
                | LangId::Llvm
                | LangId::Tex
                | LangId::Meson
                | LangId::Starlark
                | LangId::Justfile
                | LangId::Crystal
                | LangId::Ballerina
                | LangId::VimScript
                | LangId::Batch
                | LangId::Prisma
                | LangId::CapnProto
                | LangId::Cue
                | LangId::Nickel => "",
                _ => "*/",
            };

            let first_kw = LangStats::keyword_names(lang)[0];
            let sample = if lang == LangId::Json {
                format!(
                    "{first_kw}\n\
                     \"hello \\\"world\\\" \\n\"\n\
                     {first_kw}\n\
                     \n\
                     {first_kw}\n"
                )
            } else {
                format!(
                    "{first_kw} foo = \"hello \\\"world\\\" \\n\"\n\
                     {cmt} single line comment here\n\
                     {first_kw} bar(x) {{ return x + 1; }}\n\
                     {block_open} multi line\n\
                     comment block\n\
                     {block_close}\n\
                     \n\
                     {first_kw} baz = 'c';\n"
                )
            };

            let sample_bytes = sample.as_bytes();
            let mut lf_stats = LangStats::default();
            parse_into(lang, sample_bytes, &mut lf_stats);
            let sample_crlf = sample.replace('\n', "\r\n");
            let mut crlf_stats = LangStats::default();
            parse_into(lang, sample_crlf.as_bytes(), &mut crlf_stats);
            assert_eq!(lf_stats.lines(lang), crlf_stats.lines(lang), "crlf lines {:?}", lang);
            assert_eq!(lf_stats.code_lines(lang), crlf_stats.code_lines(lang), "crlf code {:?}", lang);
            assert_eq!(lf_stats.comment_lines(lang), crlf_stats.comment_lines(lang), "crlf comm {:?}", lang);
            assert_eq!(lf_stats.blank_lines(lang), crlf_stats.blank_lines(lang), "crlf blnk {:?}", lang);
            assert_eq!(lf_stats.total_keywords(lang), crlf_stats.total_keywords(lang), "crlf kw_total {:?}", lang);
            assert_eq!(lf_stats.keyword_counts(lang), crlf_stats.keyword_counts(lang), "crlf kw_counts {:?}", lang);

            for offset in 0..=sample_bytes.len() {
                let slice = &sample_bytes[..offset];
                let mut stats = LangStats::default();
                parse_into(lang, slice, &mut stats);
                assert_keyword_sum_and_metrics(lang, &stats, slice);
            }

            let multiline_quotes = b"\"line1\nline2\"\n'line3\nline4'\n`line5\nline6`\n";
            for offset in 1..=multiline_quotes.len() {
                let slice = &multiline_quotes[..offset];
                let mut stats = LangStats::default();
                parse_into(lang, slice, &mut stats);
                assert_keyword_sum_and_metrics(lang, &stats, slice);
            }

            let nested_and_special = b"/* a /* b\nc */ d */\n{- a {- b\nc -} d -}\n(* a (* b\nc *) d *)\n#| a #| b\nc |# d |#\n/+ a /+ b\nc +/ d +/\n#[ a #[ b\nc ]# d ]#\n#= a #= b\nc =# d =#\n\"\"\"triple\nquote\"\"\"\n`tmpl ${a + `${b\nc}`} end`\n";
            for offset in 1..=nested_and_special.len() {
                let slice = &nested_and_special[..offset];
                let mut stats = LangStats::default();
                parse_into(lang, slice, &mut stats);
                assert_keyword_sum_and_metrics(lang, &stats, slice);
            }

            let polyglot_special = b"SELECT 'a\\\nb' FROM t;\nlet x = {a = 1} | {b = 2}\n{|ocaml\nraw|}\n''\nnix\n#''\n#;   \r\n#;(define (f x)\n  (if x 1 2))\n#;\n(let ([y 3]) y)\n#; ; note\n#;\n; orphan\n#_(defn f [x] x)\n000100* SEQ\n000200/ PAGE\ncall foo()\nc = 1\ny = A';\nlogic a = 1'b0;\ntype 'a t = 'a\nf x' = x''\n__END__ = 1\n=pod\npod line\n=cut\n=begin\nruby line\n=end\n__END__\ntrailing\n";
            for offset in 1..=polyglot_special.len() {
                let slice = &polyglot_special[..offset];
                let mut stats = LangStats::default();
                parse_into(lang, slice, &mut stats);
                assert_keyword_sum_and_metrics(lang, &stats, slice);
            }
        }
    }

    fn assert_doc_invariants(doc_fmt: doc::DocFormatId, slice: &[u8]) {
        let mut stats = doc::DocStats::default();
        doc::parse_doc_into(doc_fmt, slice, &mut stats);
        let expected_lines = count_newlines_avx2(slice) as i64
            + i64::from(slice.last().is_some_and(|&b| b != b'\n'));
        assert_eq!(
            stats.lines,
            stats.content_lines + stats.comment_lines + stats.blank_lines,
            "doc {:?} sum mismatch",
            doc_fmt
        );
        assert_eq!(
            stats.lines, expected_lines,
            "doc {:?} lines mismatch",
            doc_fmt
        );
        if slice.last().is_some_and(|&b| b != b'\n') {
            let mut with_nl = Vec::with_capacity(slice.len() + 1);
            with_nl.extend_from_slice(slice);
            with_nl.push(b'\n');
            let mut stats_nl = doc::DocStats::default();
            doc::parse_doc_into(doc_fmt, &with_nl, &mut stats_nl);
            assert_eq!(stats, stats_nl, "doc {:?} +nl mismatch", doc_fmt);
        }
    }

    #[test]
    fn test_torture_weird_edge_cases_all_languages_and_docs() {
        let ruby_pod = b"=begin\n\nhello\n  \n=end\n";
        let mut s = LangStats::default();
        parse_into(LangId::Ruby, ruby_pod, &mut s);
        assert_eq!(s.lines(LangId::Ruby), 5);
        assert_eq!(s.comment_lines(LangId::Ruby), 3);
        assert_eq!(s.blank_lines(LangId::Ruby), 2);
        assert_eq!(s.code_lines(LangId::Ruby), 0);

        let ruby_end = b"__END__\n\ncomment\n   ";
        let mut s = LangStats::default();
        parse_into(LangId::Ruby, ruby_end, &mut s);
        assert_eq!(s.lines(LangId::Ruby), 4);
        assert_eq!(s.code_lines(LangId::Ruby), 1);
        assert_eq!(s.comment_lines(LangId::Ruby), 1);
        assert_eq!(s.blank_lines(LangId::Ruby), 2);
        assert_keyword_sum_and_metrics(LangId::Ruby, &s, ruby_end);

        let objc_at = b"@class Foo;\n@return @YES;\n";
        let mut s = LangStats::default();
        parse_into(LangId::ObjectiveC, objc_at, &mut s);
        assert_eq!(s.lines(LangId::ObjectiveC), 2);
        assert_eq!(s.code_lines(LangId::ObjectiveC), 2);
        let objc_kw = |kw: &str| {
            LangStats::keyword_names(LangId::ObjectiveC)
                .iter()
                .position(|&name| name == kw)
                .unwrap()
        };
        let counts = s.keyword_counts(LangId::ObjectiveC);
        assert_eq!(counts[objc_kw("class")], 1);
        assert_eq!(counts[objc_kw("return")], 1);
        assert_eq!(counts[objc_kw("yes")], 1);

        let tex_esc = b"100\\% real % actual comment\n\\% only escaped percent\n";
        let mut s = LangStats::default();
        parse_into(LangId::Tex, tex_esc, &mut s);
        assert_eq!(s.lines(LangId::Tex), 2);
        assert_eq!(s.code_lines(LangId::Tex), 2);
        assert_eq!(s.comment_lines(LangId::Tex), 0);

        let scala_sym = b"'symbol + 'other\nval c = 'a'\n";
        let mut s = LangStats::default();
        parse_into(LangId::Scala, scala_sym, &mut s);
        assert_eq!(s.lines(LangId::Scala), 2);
        assert_eq!(s.code_lines(LangId::Scala), 2);
        assert_eq!(s.comment_lines(LangId::Scala), 0);

        for doc_fmt in [doc::DocFormatId::Markdown, doc::DocFormatId::Svg] {
            let mut ds = doc::DocStats::default();
            doc::parse_doc_into(doc_fmt, b"<!-- a --> <!-- b -->\n", &mut ds);
            assert_eq!(ds.lines, 1);
            assert_eq!(ds.comment_lines, 1);
            assert_eq!(ds.content_lines, 0);

            let mut ds = doc::DocStats::default();
            doc::parse_doc_into(doc_fmt, b"<!-- a --> text <!-- b -->\n", &mut ds);
            assert_eq!(ds.lines, 1);
            assert_eq!(ds.content_lines, 1);
            assert_eq!(ds.comment_lines, 0);

            let mut ds = doc::DocStats::default();
            doc::parse_doc_into(doc_fmt, b"text <!--\n inside \n-->\n", &mut ds);
            assert_eq!(ds.lines, 3);
            assert_eq!(ds.content_lines, 1);
            assert_eq!(ds.comment_lines, 2);
            assert_eq!(ds.blank_lines, 0);

            let mut ds = doc::DocStats::default();
            doc::parse_doc_into(doc_fmt, b"<!--\n\n   \n-->\n", &mut ds);
            assert_eq!(ds.lines, 4);
            assert_eq!(ds.comment_lines, 4);
            assert_eq!(ds.blank_lines, 0);
            assert_eq!(ds.content_lines, 0);
        }

        let mut ds = doc::DocStats::default();
        doc::parse_doc_into(doc::DocFormatId::Json5, b"/*\n\n   \n*/\n", &mut ds);
        assert_eq!(ds.lines, 4);
        assert_eq!(ds.comment_lines, 4);
        assert_eq!(ds.blank_lines, 0);
        assert_eq!(ds.content_lines, 0);

        let mut ds = doc::DocStats::default();
        doc::parse_doc_into(doc::DocFormatId::Json5, b"/* a */ /* b */\n", &mut ds);
        assert_eq!(ds.lines, 1);
        assert_eq!(ds.comment_lines, 1);
        assert_eq!(ds.content_lines, 0);

        let mut ds = doc::DocStats::default();
        doc::parse_doc_into(doc::DocFormatId::Json5, b"/* a */ // b\n", &mut ds);
        assert_eq!(ds.lines, 1);
        assert_eq!(ds.comment_lines, 1);
        assert_eq!(ds.content_lines, 0);

        let mut ds = doc::DocStats::default();
        doc::parse_doc_into(
            doc::DocFormatId::Json5,
            b"\"// not comment\",\n\"/* not comment */\",\n1, /*\n comment \n*/\n",
            &mut ds,
        );
        assert_eq!(ds.lines, 5);
        assert_eq!(ds.content_lines, 3);
        assert_eq!(ds.comment_lines, 2);

        let mut ds = doc::DocStats::default();
        doc::parse_doc_into(
            doc::DocFormatId::RestructuredText,
            b".. note::\n.. code-block:: rust\n.. _target:\n.. [cit] ref\n.. |sub| replace:: x\n..\n.. actual comment\n",
            &mut ds,
        );
        assert_eq!(ds.lines, 7);
        assert_eq!(ds.content_lines, 5);
        assert_eq!(ds.comment_lines, 2);
        assert_eq!(ds.blank_lines, 0);

        let weird_universal = concat!(
            "\n",
            "   \t  \n",
            "#include \"a.h\"\n",
            ".globl main\n",
            "$#array $#if\n",
            "=pod\n\n=cut\n",
            "=cut\n",
            "__END__\n\nend_tail\n   \n",
            "@class @return\n",
            "100\\% ok % cmt\n",
            "'symbol + 'x'\n",
            "\"esc \\\" quote\"\n",
            "`tmpl ${1} \\` ok`\n",
            "/* block\n\n*/ // tail\n",
            "<!-- html --> text <!--\n multi \n-->\n",
            "tail_no_nl"
        );
        let mut weird_crlf = String::with_capacity(weird_universal.len() + 64);
        for b in weird_universal.bytes() {
            if b == b'\n' {
                weird_crlf.push('\r');
            }
            weird_crlf.push(b as char);
        }

        for &lang in &ALL_LANGS {
            let mut s_lf = LangStats::default();
            parse_into(lang, weird_universal.as_bytes(), &mut s_lf);
            assert_keyword_sum_and_metrics(lang, &s_lf, weird_universal.as_bytes());

            let mut s_crlf = LangStats::default();
            parse_into(lang, weird_crlf.as_bytes(), &mut s_crlf);
            assert_keyword_sum_and_metrics(lang, &s_crlf, weird_crlf.as_bytes());
            assert_eq!(s_lf.lines(lang), s_crlf.lines(lang), "lang {:?} crlf lines", lang);
            assert_eq!(s_lf.code_lines(lang), s_crlf.code_lines(lang), "lang {:?} crlf code", lang);
            assert_eq!(s_lf.comment_lines(lang), s_crlf.comment_lines(lang), "lang {:?} crlf comm", lang);
            assert_eq!(s_lf.blank_lines(lang), s_crlf.blank_lines(lang), "lang {:?} crlf blnk", lang);

            let bytes = weird_universal.as_bytes();
            for offset in 0..=bytes.len() {
                let slice = &bytes[..offset];
                let mut st = LangStats::default();
                parse_into(lang, slice, &mut st);
                assert_keyword_sum_and_metrics(lang, &st, slice);
            }
        }

        let weird_doc = b"\n  \n<!-- a --> <!-- b -->\n<!-- x --> text <!--\ninside\n-->\n.. note::\n.. comment\n.. _ref:\n// line\n/* block */\n\"/* not */\"\n1, /*\ncmt\n*/\ntail";
        let mut weird_doc_crlf = Vec::with_capacity(weird_doc.len() + 32);
        for &b in weird_doc {
            if b == b'\n' {
                weird_doc_crlf.push(b'\r');
            }
            weird_doc_crlf.push(b);
        }
        for &doc_fmt in &doc::ALL_DOC_FORMATS {
            assert_doc_invariants(doc_fmt, weird_doc);
            assert_doc_invariants(doc_fmt, &weird_doc_crlf);
            let mut d_lf = doc::DocStats::default();
            let mut d_crlf = doc::DocStats::default();
            doc::parse_doc_into(doc_fmt, weird_doc, &mut d_lf);
            doc::parse_doc_into(doc_fmt, &weird_doc_crlf, &mut d_crlf);
            assert_eq!(d_lf, d_crlf, "doc {:?} crlf mismatch", doc_fmt);
            for offset in 0..=weird_doc.len() {
                assert_doc_invariants(doc_fmt, &weird_doc[..offset]);
            }
        }
    }
}
