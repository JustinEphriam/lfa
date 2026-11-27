use super::custom::*;
use super::lexer::{Spec, SpecialAction};
use super::LANG_COUNT;

pub const ABAP_KEYWORDS: &[&str] = &[
    "append", "at", "by", "call", "case", "catch", "check", "class", "clear", "commit", "constants", "continue", "data", "delete", "do", "else", "elseif", "endat", "endcase", "endclass", "enddo", "endform", "endfunction", "endif", "endinterface", "endloop", "endmethod", "endtry", "endwhile", "exit", "form", "from", "function", "group", "having", "if", "insert", "interface", "into", "loop", "message", "method", "modify", "order", "perform", "program", "raise", "read", "report", "return", "rollback", "select", "sort", "tables", "try", "types", "update", "when", "where", "while", "write",
];
pub const ABNF_KEYWORDS: &[&str] = &[
    "alpha", "bit", "char", "cr", "crlf", "ctl", "digit", "dquote", "hexdig", "htab", "lf", "lwsp", "octet", "sp", "vchar", "wsp",
];
pub const ACTIONSCRIPT_KEYWORDS: &[&str] = &[
    "as", "break", "case", "catch", "class", "const", "continue", "default", "delete", "do", "dynamic", "else", "extends", "final", "finally", "for", "function", "get", "if", "implements", "import", "in", "include", "instanceof", "interface", "internal", "is", "native", "new", "override", "package", "private", "protected", "public", "return", "set", "static", "super", "switch", "this", "throw", "try", "typeof", "use", "var", "void", "while", "with",
];
pub const ADA_KEYWORDS: &[&str] = &[
    "abort", "abs", "abstract", "accept", "access", "aliased", "all", "and", "array", "at", "begin", "body", "case", "constant", "declare", "delay", "delta", "digits", "do", "else", "elsif", "end", "entry", "exception", "exit", "for", "function", "generic", "goto", "if", "in", "interface", "is", "limited", "loop", "mod", "new", "not", "null", "of", "or", "others", "out", "overriding", "package", "pragma", "private", "procedure", "protected", "raise", "range", "record", "rem", "renames", "requeue", "return", "reverse", "select", "separate", "some", "subtype", "tagged", "task", "terminate", "then", "type", "until", "use", "when", "while", "with", "xor",
];
pub const AGDA_KEYWORDS: &[&str] = &[
    "codata", "constructor", "data", "field", "hiding", "import", "in", "instance", "interleaved", "let", "macro", "module", "mutual", "open", "pattern", "postulate", "primitive", "public", "record", "renaming", "rewrite", "syntax", "using", "variable", "where", "with",
];
pub const AL_KEYWORDS: &[&str] = &[
    "begin", "case", "codeunit", "do", "downto", "else", "end", "enum", "enumextension", "exit", "field", "for", "foreach", "if", "in", "interface", "of", "page", "pageextension", "permissionset", "procedure", "query", "repeat", "report", "reportextension", "table", "tableextension", "then", "to", "trigger", "until", "var", "while", "xmlport",
];
pub const ALLOY_KEYWORDS: &[&str] = &[
    "abstract", "all", "and", "as", "assert", "check", "disj", "else", "enum", "exactly", "extends", "fact", "for", "fun", "iff", "implies", "in", "let", "lone", "module", "no", "not", "one", "open", "or", "pred", "run", "seq", "set", "sig", "some",
];
pub const APEX_KEYWORDS: &[&str] = &[
    "abstract", "after", "before", "break", "catch", "class", "continue", "delete", "do", "else", "enum", "extends", "final", "finally", "for", "get", "global", "if", "implements", "inherited", "insert", "interface", "merge", "new", "null", "override", "private", "protected", "public", "return", "set", "sharing", "static", "super", "switch", "testmethod", "this", "throw", "transient", "trigger", "try", "undelete", "update", "upsert", "virtual", "void", "when", "while", "with", "without",
];
pub const APPLESCRIPT_KEYWORDS: &[&str] = &[
    "about", "after", "and", "as", "at", "before", "beginning", "but", "by", "div", "else", "end", "error", "every", "false", "first", "from", "get", "if", "in", "is", "it", "mod", "my", "not", "of", "on", "or", "repeat", "return", "set", "tell", "then", "to", "true", "where", "with",
];
pub const ARDUINO_KEYWORDS: &[&str] = &[
    "analogRead", "analogWrite", "boolean", "break", "byte", "case", "char", "const", "continue", "default", "delay", "digitalRead", "digitalWrite", "do", "double", "else", "float", "for", "if", "int", "long", "loop", "micros", "millis", "pinMode", "return", "setup", "static", "switch", "void", "while",
];
pub const ASSEMBLY_KEYWORDS: &[&str] = &[
    "align", "bits", "bss", "byte", "data", "db", "dd", "dq", "dt", "dw", "dword", "endm", "endp", "equ", "extern", "global", "globl", "incbin", "include", "macro", "offset", "org", "proc", "ptr", "qword", "resb", "resd", "resq", "resw", "rodata", "section", "segment", "text", "word",
];
pub const ASTRO_KEYWORDS: &[&str] = &[
    "Astro", "client", "defineMiddleware", "getCollection", "getEntry", "getEntryBySlug", "getStaticPaths", "inferEntrySchema", "isDbError", "props", "redirect", "render", "request", "response", "slots", "url",
];
pub const ASYMPTOTE_KEYWORDS: &[&str] = &[
    "access", "all", "and", "bcast", "break", "bsave", "case", "catch", "continue", "cycle", "default", "do", "drop", "else", "explicit", "for", "from", "goto", "if", "import", "include", "new", "operator", "return", "static", "struct", "switch", "this", "try", "typedef", "unravel", "while",
];
pub const ATS_KEYWORDS: &[&str] = &[
    "absprop", "abstype", "absview", "absviewtype", "assume", "case", "dataprop", "datasort", "datatype", "dataview", "dataviewtype", "dynload", "else", "end", "fn", "fnx", "for", "fun", "if", "implement", "in", "let", "local", "praxi", "prfun", "prval", "prvar", "staload", "then", "val", "var", "where", "while", "with",
];
pub const AUTOHOTKEY_KEYWORDS: &[&str] = &[
    "break", "case", "catch", "class", "continue", "critical", "default", "else", "finally", "for", "global", "goto", "if", "loop", "return", "static", "switch", "throw", "try", "until", "while",
];
pub const AUTOIT_KEYWORDS: &[&str] = &[
    "case", "const", "continuecase", "continueloop", "default", "dim", "do", "else", "elseif", "endfunc", "endif", "endselect", "endswitch", "endwith", "enum", "exit", "exitloop", "for", "func", "global", "if", "in", "local", "next", "null", "reldim", "return", "select", "static", "step", "switch", "then", "to", "until", "volatile", "wend", "while", "with",
];
pub const AWK_KEYWORDS: &[&str] = &[
    "atan2", "break", "close", "continue", "cos", "delete", "do", "else", "exit", "exp", "fflush", "for", "function", "getline", "gsub", "if", "in", "index", "int", "length", "log", "match", "next", "nextfile", "print", "printf", "rand", "return", "sin", "split", "sprintf", "sqrt", "srand", "sub", "substr", "system", "tolower", "toupper", "while",
];
pub const BALLERINA_KEYWORDS: &[&str] = &[
    "abstract", "annotation", "any", "anydata", "as", "ascending", "async", "boolean", "break", "byte", "catch", "channel", "check", "checkpanic", "client", "commit", "committer", "const", "continue", "decimal", "default", "descending", "distinct", "do", "else", "enum", "equals", "error", "external", "fail", "false", "final", "finally", "float", "flush", "fork", "from", "function", "future", "handle", "if", "import", "in", "int", "is", "isolated", "join", "json", "let", "limit", "lock", "map", "match", "new", "object", "on", "order", "panic", "parameter", "record", "remote", "resource", "retry", "return", "returns", "rollback", "select", "service", "source", "start", "stream", "string", "table", "transaction", "transactional", "trap", "true", "type", "typedesc", "typeof", "var", "version", "wait", "where", "while", "worker", "xml", "xmlns",
];
pub const BASH_KEYWORDS: &[&str] = &[
    "case", "coproc", "do", "done", "elif", "else", "esac", "export", "fi", "for", "function", "if", "in", "local", "readonly", "return", "select", "then", "time", "until", "while",
];
pub const BATCH_KEYWORDS: &[&str] = &[
    "assoc", "attrib", "call", "cd", "chcp", "chdir", "cls", "cmd", "color", "copy", "date", "del", "dir", "echo", "endlocal", "erase", "errorlevel", "exist", "exit", "find", "findstr", "for", "ftype", "goto", "if", "in", "md", "mkdir", "move", "not", "off", "on", "pause", "popd", "pushd", "rd", "ren", "rename", "rmdir", "set", "setlocal", "shift", "start", "time", "title", "type", "ver", "verify", "vol",
];
pub const BICEP_KEYWORDS: &[&str] = &[
    "as", "existing", "false", "for", "func", "if", "import", "in", "metadata", "module", "null", "output", "param", "resource", "targetScope", "true", "type", "var", "with",
];
pub const BLITZMAX_KEYWORDS: &[&str] = &[
    "array", "asc", "byte", "case", "chr", "const", "continue", "default", "double", "eachin", "else", "elseif", "endif", "endselect", "endtype", "exit", "extends", "false", "field", "float", "for", "forever", "function", "global", "if", "import", "include", "int", "len", "local", "long", "method", "module", "next", "null", "object", "ptr", "repeat", "return", "select", "self", "short", "step", "string", "super", "then", "to", "true", "type", "until", "var", "varptr", "wend", "while",
];
pub const BLUESPEC_KEYWORDS: &[&str] = &[
    "action", "actionvalue", "case", "else", "endaction", "endactionvalue", "endcase", "endfunction", "endinterface", "endmethod", "endmodule", "endpackage", "endrule", "enum", "export", "for", "function", "if", "import", "interface", "method", "module", "package", "return", "rule", "struct", "typedef", "union", "while",
];
pub const BQN_KEYWORDS: &[&str] = &[
    "alias", "break", "continue", "define", "else", "export", "for", "if", "import", "let", "mut", "namespace", "return", "self", "state", "var", "while",
];
pub const C_KEYWORDS: &[&str] = &[
    "auto", "break", "case", "char", "const", "continue", "default", "do", "double", "else", "enum", "extern", "float", "for", "goto", "if", "int", "long", "register", "return", "short", "signed", "sizeof", "static", "struct", "switch", "typedef", "union", "unsigned", "void", "volatile", "while", "inline", "restrict", "_Bool", "_Complex", "_Imaginary", "_Alignas", "_Alignof", "_Atomic", "_Static_assert", "_Noreturn", "_Thread_local", "_Generic", "_BitInt", "typeof", "typeof_unqual", "_Decimal128", "_Decimal32", "_Decimal64", "alignas", "alignof", "bool", "constexpr", "false", "nullptr", "static_assert", "thread_local", "true",
];
pub const CAIRO_KEYWORDS: &[&str] = &[
    "break", "const", "continue", "else", "enum", "false", "fn", "if", "impl", "let", "loop", "match", "mod", "mut", "ref", "return", "struct", "trait", "true", "type", "use", "while",
];
pub const CAPNP_KEYWORDS: &[&str] = &[
    "AnyPointer", "Bool", "Capability", "Data", "Float32", "Float64", "Int16", "Int32", "Int64", "Int8", "List", "Text", "UInt16", "UInt32", "UInt64", "UInt8", "Void", "annotation", "const", "enum", "extends", "false", "group", "import", "interface", "struct", "true", "union", "using", "void",
];
pub const CARP_KEYWORDS: &[&str] = &[
    "case", "def", "defdynamic", "defn", "defndynamic", "do", "doc", "elif", "else", "fn", "if", "let", "match", "not", "ref", "sig", "the", "use", "while",
];
pub const CEYLON_KEYWORDS: &[&str] = &[
    "abstract", "actual", "alias", "assert", "assign", "case", "catch", "class", "default", "dynamic", "else", "exists", "finally", "for", "formal", "function", "given", "if", "import", "interface", "is", "let", "module", "new", "nonempty", "object", "package", "return", "shared", "super", "switch", "then", "this", "throw", "try", "value", "variable", "void", "while",
];
pub const CHAPEL_KEYWORDS: &[&str] = &[
    "align", "as", "atomic", "begin", "bool", "borrowed", "break", "by", "bytes", "catch", "class", "cobegin", "coforall", "complex", "config", "const", "continue", "defer", "delete", "dmapped", "do", "domain", "else", "enum", "except", "export", "extern", "false", "finally", "for", "forall", "foreach", "forwarding", "imag", "import", "in", "include", "index", "init", "inline", "inout", "int", "iter", "label", "lambda", "let", "lifetime", "local", "manage", "module", "new", "nil", "noinit", "on", "only", "operator", "otherwise", "out", "override", "owned", "param", "pragma", "primitive", "private", "proc", "public", "real", "record", "reduce", "ref", "require", "return", "scan", "select", "serial", "shared", "single", "sparse", "string", "subdomain", "sync", "then", "this", "throw", "throws", "true", "try", "type", "uint", "union", "unmanaged", "use", "var", "void", "when", "where", "while", "with", "yield", "zip",
];
pub const CHUCK_KEYWORDS: &[&str] = &[
    "break", "class", "const", "continue", "do", "else", "extends", "false", "for", "fun", "function", "if", "implements", "interface", "new", "now", "null", "public", "pure", "repeat", "return", "same", "spork", "static", "true", "until", "while",
];
pub const CLARITY_KEYWORDS: &[&str] = &[
    "begin", "bool", "buff", "contract", "define", "err", "filter", "fold", "ft", "if", "int", "let", "list", "map", "match", "nft", "none", "ok", "principal", "some", "tuple", "uint",
];
pub const CLEAN_KEYWORDS: &[&str] = &[
    "case", "class", "code", "default", "definition", "derive", "export", "from", "generic", "if", "implementation", "import", "in", "infix", "infixl", "infixr", "instance", "let", "module", "of", "special", "where", "with",
];
pub const CLISP_KEYWORDS: &[&str] = &[
    "and", "car", "cdr", "cond", "cons", "defmacro", "defpackage", "defparameter", "defstruct", "defun", "defvar", "format", "lambda", "let", "loop", "nil", "or", "print", "progn", "quote", "return", "setq", "unless", "when",
];
pub const CLOJURE_KEYWORDS: &[&str] = &[
    "case", "catch", "cond", "condp", "def", "defmacro", "defmethod", "defmulti", "defonce", "defprotocol", "defstruct", "deftype", "do", "finally", "fn", "if", "import", "let", "loop", "ns", "quote", "recur", "refer", "require", "throw", "try", "use", "var", "when",
];
pub const CMAKE_KEYWORDS: &[&str] = &[
    "add_definitions", "add_dependencies", "add_executable", "add_library", "add_subdirectory", "add_test", "cmake_policy", "configure_file", "else", "elseif", "enable_language", "enable_testing", "endforeach", "endfunction", "endif", "endmacro", "endwhile", "execute_process", "export", "file", "find_file", "find_library", "find_package", "find_path", "find_program", "foreach", "function", "get_property", "if", "include", "install", "link_directories", "list", "macro", "mark_as_advanced", "message", "option", "project", "return", "set", "set_property", "string", "unset", "while",
];
pub const COBOL_KEYWORDS: &[&str] = &[
    "accept", "add", "call", "close", "compute", "copy", "data", "display", "divide", "division", "else", "end", "environment", "evaluate", "exit", "fd", "file", "goback", "identification", "if", "initialize", "inspect", "merge", "move", "multiply", "open", "perform", "pic", "procedure", "read", "release", "return", "rewrite", "search", "section", "set", "sort", "start", "stop", "string", "subtract", "unstring", "use", "when",
];
pub const COFFEESCRIPT_KEYWORDS: &[&str] = &[
    "and", "break", "by", "catch", "class", "continue", "debugger", "default", "delete", "do", "else", "export", "extends", "false", "finally", "for", "if", "import", "in", "instanceof", "is", "isnt", "loop", "new", "no", "not", "null", "of", "off", "on", "or", "return", "super", "switch", "then", "this", "throw", "true", "try", "typeof", "undefined", "unless", "until", "when", "while", "yield",
];
pub const CPP_KEYWORDS: &[&str] = &[
    "alignas", "alignof", "and", "and_eq", "asm", "atomic_cancel", "atomic_commit", "atomic_noexcept", "auto", "bitand", "bitor", "bool", "break", "case", "catch", "char", "char8_t", "char16_t", "char32_t", "class", "compl", "concept", "const", "consteval", "constexpr", "constinit", "const_cast", "continue", "co_await", "co_return", "co_yield", "decltype", "default", "delete", "do", "double", "dynamic_cast", "else", "enum", "explicit", "export", "extern", "false", "final", "float", "for", "friend", "goto", "if", "inline", "int", "long", "mutable", "namespace", "new", "noexcept", "not", "not_eq", "nullptr", "operator", "or", "or_eq", "override", "private", "protected", "public", "register", "reinterpret_cast", "requires", "return", "short", "signed", "sizeof", "static", "static_assert", "static_cast", "struct", "switch", "template", "this", "thread_local", "throw", "true", "try", "typedef", "typeid", "typename", "union", "unsigned", "using", "virtual", "void", "volatile", "wchar_t", "while", "xor", "xor_eq",
];
pub const CRYSTAL_KEYWORDS: &[&str] = &[
    "__DIR__", "__FILE__", "__LINE__", "abstract", "alias", "annotation", "as", "asm", "begin", "break", "case", "class", "def", "do", "else", "elsif", "end", "ensure", "enum", "extend", "false", "for", "fun", "if", "in", "include", "instance_sizeof", "lib", "macro", "module", "next", "nil", "of", "out", "pointerof", "private", "protected", "rescue", "return", "select", "self", "sizeof", "struct", "super", "then", "true", "type", "typeof", "uninitialized", "union", "unless", "until", "verbatim", "when", "while", "with", "yield",
];
pub const CSHARP_KEYWORDS: &[&str] = &[
    "abstract", "as", "base", "bool", "break", "byte", "case", "catch", "char", "checked", "class", "const", "continue", "decimal", "default", "delegate", "do", "double", "else", "enum", "event", "explicit", "extern", "false", "finally", "fixed", "float", "for", "foreach", "goto", "if", "implicit", "in", "init", "int", "interface", "internal", "is", "lock", "long", "namespace", "new", "null", "object", "operator", "out", "override", "params", "private", "protected", "public", "readonly", "record", "ref", "return", "sbyte", "sealed", "short", "sizeof", "stackalloc", "static", "string", "struct", "switch", "this", "throw", "true", "try", "typeof", "uint", "ulong", "unchecked", "unsafe", "ushort", "using", "var", "virtual", "void", "volatile", "while", "yield",
];
pub const CSS_KEYWORDS: &[&str] = &[
    "animation", "background", "border", "bottom", "box", "clear", "color", "column", "content", "cursor", "display", "filter", "flex", "float", "font", "gap", "grid", "height", "inline", "inset", "left", "letter", "line", "list", "margin", "max", "min", "opacity", "order", "outline", "overflow", "padding", "perspective", "pointer", "position", "quotes", "resize", "right", "rotate", "scale", "scroll", "stroke", "table", "text", "top", "transform", "transition", "translate", "user", "vertical", "visibility", "white", "width", "word",
];
pub const CUDA_KEYWORDS: &[&str] = &[
    "__activemask", "__ballot_sync", "__constant__", "__device__", "__forceinline__", "__global__", "__host__", "__inline__", "__managed__", "__noinline__", "__restrict__", "__shared__", "__shfl_down_sync", "__shfl_sync", "__shfl_up_sync", "__shfl_xor_sync", "__syncthreads", "__syncthreads_or", "__syncwarp", "__threadfence", "auto", "blockDim", "blockIdx", "break", "case", "catch", "char", "class", "const", "continue", "default", "delete", "do", "double", "else", "enum", "explicit", "export", "extern", "false", "float", "for", "friend", "goto", "gridDim", "if", "inline", "int", "long", "mutable", "namespace", "new", "operator", "private", "protected", "public", "register", "return", "short", "signed", "sizeof", "static", "struct", "switch", "template", "this", "threadIdx", "throw", "true", "try", "typedef", "typeid", "typename", "union", "unsigned", "using", "virtual", "void", "volatile", "warpSize", "while",
];
pub const CUE_KEYWORDS: &[&str] = &[
    "false", "for", "if", "import", "in", "let", "null", "package", "true",
];
pub const CYPHER_KEYWORDS: &[&str] = &[
    "asc", "by", "call", "case", "create", "delete", "desc", "detach", "else", "end", "limit", "match", "merge", "optional", "order", "remove", "return", "set", "skip", "then", "union", "unwind", "when", "where", "with", "yield",
];
pub const D_KEYWORDS: &[&str] = &[
    "abstract", "alias", "align", "asm", "assert", "auto", "body", "bool", "byte", "case", "cast", "catch", "cdouble", "cent", "cfloat", "char", "class", "const", "continue", "creal", "dchar", "debug", "default", "delegate", "delete", "deprecated", "do", "double", "else", "enum", "export", "extern", "false", "final", "finally", "float", "for", "foreach", "foreach_reverse", "function", "goto", "idouble", "if", "ifloat", "immutable", "import", "in", "inout", "int", "interface", "invariant", "ireal", "is", "lazy", "long", "macro", "mixin", "module", "new", "nothrow", "null", "out", "override", "package", "pragma", "private", "protected", "public", "pure", "real", "ref", "return", "scope", "shared", "short", "static", "struct", "super", "switch", "synchronized", "template", "this", "throw", "true", "try", "typeid", "typeof", "ubyte", "ucent", "uint", "ulong", "union", "unittest", "ushort", "version", "void", "wchar", "while", "with",
];
pub const DART_KEYWORDS: &[&str] = &[
    "abstract", "as", "assert", "async", "await", "base", "break", "case", "catch", "class", "const", "continue", "covariant", "default", "deferred", "do", "dynamic", "else", "enum", "export", "extends", "extension", "external", "factory", "false", "final", "finally", "for", "function", "get", "hide", "if", "implements", "import", "in", "interface", "is", "late", "library", "mixin", "new", "null", "of", "on", "operator", "part", "required", "rethrow", "return", "sealed", "set", "show", "static", "super", "switch", "sync", "this", "throw", "true", "try", "typedef", "var", "void", "when", "while", "with", "yield",
];
pub const DHALL_KEYWORDS: &[&str] = &[
    "Infinity", "NaN", "Some", "as", "assert", "else", "forall", "if", "in", "let", "merge", "missing", "then", "toMap", "using", "with",
];
pub const DOCKERFILE_KEYWORDS: &[&str] = &[
    "add", "arg", "cmd", "copy", "entrypoint", "env", "expose", "from", "healthcheck", "label", "maintainer", "onbuild", "run", "shell", "stopsignal", "user", "volume", "workdir",
];
pub const DYLAN_KEYWORDS: &[&str] = &[
    "begin", "block", "case", "class", "cleanup", "constant", "define", "else", "end", "exception", "finally", "for", "function", "generic", "if", "let", "library", "local", "method", "module", "select", "slot", "unless", "until", "variable", "when", "while",
];
pub const EIFFEL_KEYWORDS: &[&str] = &[
    "all", "check", "class", "create", "creation", "debug", "do", "else", "elseif", "end", "ensure", "export", "feature", "from", "if", "inherit", "inspect", "invariant", "is", "loop", "not", "old", "once", "or", "redefine", "rename", "require", "rescue", "retry", "select", "then", "undefine", "until", "variant", "when",
];
pub const ELISP_KEYWORDS: &[&str] = &[
    "cond", "defcustom", "defmacro", "defun", "defvar", "if", "lambda", "let", "progn", "provide", "require", "setq", "unless", "when", "while",
];
pub const ELIXIR_KEYWORDS: &[&str] = &[
    "after", "alias", "and", "case", "catch", "cond", "def", "defdelegate", "defimpl", "defmacro", "defmacrop", "defmodule", "defoverridable", "defp", "defprotocol", "defstruct", "do", "else", "end", "false", "fn", "for", "if", "import", "in", "nil", "not", "or", "quote", "raise", "receive", "require", "rescue", "reraise", "throw", "true", "unless", "unquote", "use", "when", "with",
];
pub const ELM_KEYWORDS: &[&str] = &[
    "alias", "as", "case", "else", "exposing", "if", "import", "in", "let", "module", "of", "port", "then", "type", "where",
];
pub const ERLANG_KEYWORDS: &[&str] = &[
    "after", "and", "andalso", "band", "begin", "bnot", "bor", "bsl", "bsr", "bxor", "case", "catch", "cond", "div", "end", "fun", "if", "let", "not", "of", "or", "orelse", "receive", "rem", "try", "when", "xor",
];
pub const FACTOR_KEYWORDS: &[&str] = &[
    "bi", "call", "dip", "drop", "dup", "if", "keep", "loop", "nip", "over", "pick", "return", "rot", "swap", "tri", "unless", "until", "when", "while",
];
pub const FANTOM_KEYWORDS: &[&str] = &[
    "abstract", "as", "assert", "break", "case", "catch", "class", "const", "continue", "default", "do", "else", "false", "final", "finally", "for", "if", "import", "is", "isnot", "mixin", "native", "new", "null", "once", "override", "private", "protected", "public", "readonly", "return", "static", "super", "switch", "this", "throw", "true", "try", "using", "virtual", "volatile", "while",
];
pub const FENNEL_KEYWORDS: &[&str] = &[
    "case", "each", "fn", "for", "global", "if", "lambda", "let", "local", "macro", "macros", "match", "set", "var", "when", "while",
];
pub const FIRRTL_KEYWORDS: &[&str] = &[
    "Analog", "AsyncReset", "Clock", "Reset", "SInt", "UInt", "circuit", "clock", "else", "extmodule", "input", "inst", "invalid", "is", "mem", "module", "node", "output", "printf", "reg", "reset", "skip", "stop", "when", "wire", "with",
];
pub const FISH_KEYWORDS: &[&str] = &[
    "and", "argparse", "begin", "break", "builtin", "case", "command", "contains", "continue", "echo", "else", "emit", "end", "eval", "exec", "exit", "for", "function", "if", "not", "or", "read", "return", "set", "source", "status", "switch", "test", "while",
];
pub const FLATBUFFERS_KEYWORDS: &[&str] = &[
    "attribute", "bool", "byte", "double", "enum", "false", "file_extension", "file_identifier", "float", "include", "int", "long", "namespace", "null", "root_type", "rpc_service", "short", "string", "struct", "table", "true", "ubyte", "uint", "ulong", "union", "ushort",
];
pub const FORTH_KEYWORDS: &[&str] = &[
    "again", "begin", "constant", "create", "do", "does", "else", "exit", "if", "leave", "loop", "recurse", "repeat", "then", "until", "variable", "while",
];
pub const FORTRAN_KEYWORDS: &[&str] = &[
    "allocate", "assign", "associate", "backspace", "block", "call", "case", "close", "common", "complex", "contains", "continue", "cycle", "data", "deallocate", "dimension", "do", "double", "elemental", "else", "elseif", "elsewhere", "end", "enddo", "endfunction", "endif", "endmodule", "endprogram", "endsubroutine", "entry", "equivalence", "exit", "external", "file", "flush", "forall", "format", "function", "generic", "goto", "if", "implicit", "import", "in", "include", "inout", "inquire", "integer", "intent", "interface", "intrinsic", "logical", "module", "namelist", "none", "nullify", "only", "open", "operator", "optional", "out", "parameter", "pointer", "precision", "print", "private", "procedure", "program", "public", "pure", "read", "real", "recursive", "result", "return", "rewind", "save", "select", "sequence", "stop", "submodule", "subroutine", "target", "then", "type", "use", "value", "volatile", "wait", "where", "while", "write",
];
pub const FSHARP_KEYWORDS: &[&str] = &[
    "abstract", "and", "as", "assert", "base", "begin", "class", "default", "delegate", "do", "done", "downcast", "downto", "elif", "else", "end", "exception", "extern", "false", "finally", "fixed", "for", "fun", "function", "global", "if", "in", "inherit", "inline", "interface", "internal", "lazy", "let", "match", "member", "module", "mutable", "namespace", "new", "not", "null", "of", "open", "or", "override", "private", "public", "rec", "return", "select", "static", "struct", "then", "to", "true", "try", "type", "upcast", "use", "val", "void", "when", "while", "with", "yield",
];
pub const GDSCRIPT_KEYWORDS: &[&str] = &[
    "as", "assert", "await", "break", "class", "class_name", "const", "continue", "elif", "else", "enum", "extends", "for", "func", "if", "is", "match", "pass", "preload", "return", "self", "signal", "static", "var", "void", "while",
];
pub const GHERKIN_KEYWORDS: &[&str] = &[
    "and", "background", "but", "example", "examples", "feature", "given", "outline", "rule", "rules", "scenario", "then", "when",
];
pub const GLEAM_KEYWORDS: &[&str] = &[
    "as", "assert", "auto", "case", "const", "delegate", "derive", "echo", "else", "fn", "if", "import", "let", "opaque", "panic", "pub", "todo", "type", "use",
];
pub const GLSL_KEYWORDS: &[&str] = &[
    "attribute", "break", "case", "centroid", "const", "continue", "default", "discard", "dmat2", "dmat3", "dmat4", "do", "double", "dvec2", "dvec3", "dvec4", "else", "flat", "float", "for", "highp", "if", "in", "inout", "int", "invariant", "layout", "lowp", "mat2", "mat3", "mat4", "mediump", "noperspective", "out", "patch", "precision", "return", "sample", "smooth", "struct", "subroutine", "switch", "uint", "uniform", "uvec2", "uvec3", "uvec4", "varying", "vec2", "vec3", "vec4", "void", "while",
];
pub const GNUPLOT_KEYWORDS: &[&str] = &[
    "bind", "call", "cd", "clear", "do", "evaluate", "exit", "fit", "help", "history", "if", "import", "load", "lower", "pause", "plot", "print", "printerr", "pwd", "quit", "raise", "refresh", "replot", "reread", "reset", "save", "set", "show", "splot", "stats", "system", "test", "undefine", "unset", "update", "while",
];
pub const GO_KEYWORDS: &[&str] = &[
    "break", "case", "chan", "const", "continue", "default", "defer", "else", "fallthrough", "for", "func", "go", "goto", "if", "import", "interface", "map", "package", "range", "return", "select", "struct", "switch", "type", "var",
];
pub const GRAIN_KEYWORDS: &[&str] = &[
    "as", "assert", "box", "break", "catch", "continue", "else", "enum", "export", "fail", "foreign", "from", "if", "import", "let", "match", "module", "mut", "primitive", "rec", "record", "return", "throw", "try", "type", "void", "wasm", "while",
];
pub const GRAPHQL_KEYWORDS: &[&str] = &[
    "directive", "enum", "extend", "false", "fragment", "implements", "input", "interface", "mutation", "null", "on", "query", "repeatable", "scalar", "schema", "subscription", "true", "type", "union",
];
pub const GROOVY_KEYWORDS: &[&str] = &[
    "as", "assert", "boolean", "break", "byte", "case", "catch", "char", "class", "const", "continue", "def", "default", "do", "double", "else", "enum", "extends", "false", "finally", "float", "for", "goto", "if", "implements", "import", "in", "instanceof", "int", "interface", "long", "native", "new", "null", "package", "return", "short", "super", "switch", "this", "throw", "throws", "trait", "true", "try", "var", "void", "volatile", "while", "yield",
];
pub const HARE_KEYWORDS: &[&str] = &[
    "abort", "alloc", "append", "assert", "case", "const", "def", "defer", "delete", "else", "export", "fn", "for", "free", "if", "len", "let", "match", "nullable", "offset", "return", "size", "static", "struct", "switch", "type", "use", "vaarg", "valist", "vastart", "yield",
];
pub const HASKELL_KEYWORDS: &[&str] = &[
    "anyclass", "as", "case", "class", "data", "default", "deriving", "do", "else", "family", "forall", "foreign", "hiding", "if", "import", "in", "infix", "infixl", "infixr", "instance", "let", "mdo", "module", "newtype", "of", "pattern", "qualified", "role", "static", "stock", "then", "type", "via", "where",
];
pub const HAXE_KEYWORDS: &[&str] = &[
    "abstract", "as", "break", "case", "cast", "catch", "class", "continue", "default", "do", "dynamic", "else", "enum", "extends", "extern", "false", "final", "for", "function", "if", "implements", "import", "in", "inline", "interface", "is", "macro", "new", "null", "operator", "overload", "override", "package", "private", "public", "return", "static", "switch", "this", "throw", "true", "try", "typedef", "untyped", "using", "var", "while",
];
pub const HCL_KEYWORDS: &[&str] = &[
    "data", "default", "description", "dynamic", "locals", "module", "output", "provider", "resource", "terraform", "type", "validation", "variable",
];
pub const HLSL_KEYWORDS: &[&str] = &[
    "bool", "break", "cbuffer", "centroid", "column_major", "compile", "const", "continue", "default", "discard", "do", "double", "dword", "else", "export", "extern", "false", "float", "for", "groupshared", "half", "if", "in", "inline", "inout", "int", "linear", "matrix", "namespace", "nointerpolation", "noperspective", "null", "out", "packoffset", "precise", "register", "return", "row_major", "sample", "sampler", "shared", "snorm", "static", "struct", "switch", "tbuffer", "technique", "true", "typedef", "uint", "uniform", "unorm", "vector", "void", "volatile", "while",
];
pub const HOLYC_KEYWORDS: &[&str] = &[
    "Bool", "F64", "I16", "I32", "I64", "I8", "U0", "U16", "U32", "U64", "U8", "asm", "break", "case", "catch", "class", "default", "do", "else", "extern", "for", "goto", "if", "inline", "offset", "public", "return", "sizeof", "static", "switch", "throw", "try", "union", "while",
];
pub const HTML_KEYWORDS: &[&str] = &[
    "abbr", "address", "area", "article", "aside", "audio", "base", "bdi", "bdo", "blockquote", "body", "button", "canvas", "caption", "cite", "code", "colgroup", "data", "datalist", "details", "dfn", "dialog", "embed", "fieldset", "figcaption", "figure", "footer", "form", "head", "header", "hgroup", "html", "iframe", "input", "label", "legend", "link", "main", "mark", "menu", "meta", "meter", "noscript", "object", "optgroup", "option", "output", "picture", "progress", "ruby", "samp", "script", "search", "section", "select", "slot", "small", "source", "span", "strong", "style", "summary", "table", "tbody", "template", "textarea", "tfoot", "thead", "time", "title", "track", "video",
];
pub const HY_KEYWORDS: &[&str] = &[
    "assert", "cond", "defclass", "defmacro", "defmain", "defn", "except", "finally", "for", "if", "import", "raise", "require", "return", "setv", "try", "when", "while", "yield",
];
pub const IDRIS_KEYWORDS: &[&str] = &[
    "Type", "auto", "case", "covering", "data", "default", "do", "else", "export", "if", "implementation", "implicit", "import", "in", "infix", "infixl", "infixr", "interface", "let", "module", "mutual", "namespace", "of", "parameters", "partial", "prefix", "private", "public", "record", "then", "total", "type", "where",
];
pub const IO_KEYWORDS: &[&str] = &[
    "block", "break", "call", "catch", "clone", "continue", "else", "for", "forward", "if", "list", "loop", "method", "perform", "proto", "resend", "return", "self", "sender", "super", "then", "try", "type", "while",
];
pub const J_LANG_KEYWORDS: &[&str] = &[
    "assert", "break", "case", "catch", "catchd", "catcht", "continue", "do", "else", "elseif", "end", "fcase", "for", "if", "return", "select", "throw", "trap", "try", "while", "whilst",
];
pub const JANET_KEYWORDS: &[&str] = &[
    "break", "case", "cond", "def", "default", "defer", "defmacro", "defn", "error", "false", "fn", "for", "if", "import", "loop", "nil", "prompt", "quasiquote", "quote", "return", "splice", "true", "try", "unless", "unquote", "use", "var", "when", "while",
];
pub const JAVA_KEYWORDS: &[&str] = &[
    "abstract", "assert", "boolean", "break", "byte", "case", "catch", "char", "class", "const", "continue", "default", "do", "double", "else", "enum", "extends", "false", "final", "finally", "float", "for", "goto", "if", "implements", "import", "instanceof", "int", "interface", "long", "native", "new", "null", "package", "private", "protected", "public", "record", "return", "short", "static", "strictfp", "super", "switch", "synchronized", "this", "throw", "throws", "transient", "true", "try", "void", "volatile", "while", "yield",
];
pub const JAVASCRIPT_KEYWORDS: &[&str] = &[
    "async", "await", "break", "case", "catch", "class", "const", "continue", "debugger", "default", "delete", "do", "else", "enum", "export", "extends", "false", "finally", "for", "function", "if", "import", "in", "instanceof", "let", "new", "null", "return", "static", "super", "switch", "this", "throw", "true", "try", "typeof", "var", "void", "while", "with", "yield",
];
pub const JSON_KEYWORDS: &[&str] = &[
    "false", "null", "true",
];
pub const JSONNET_KEYWORDS: &[&str] = &[
    "assert", "else", "error", "false", "for", "function", "if", "import", "importbin", "importstr", "in", "local", "null", "self", "super", "tailcall", "then", "true",
];
pub const JULIA_KEYWORDS: &[&str] = &[
    "baremodule", "begin", "break", "catch", "const", "continue", "do", "else", "elseif", "end", "export", "finally", "for", "function", "global", "if", "import", "let", "local", "macro", "module", "mutable", "primitive", "quote", "return", "struct", "try", "using", "while",
];
pub const JUST_KEYWORDS: &[&str] = &[
    "alias", "assert", "else", "export", "false", "if", "import", "mod", "set", "true",
];
pub const KDL_KEYWORDS: &[&str] = &[
    "false", "inf", "nan", "null", "true",
];
pub const KOKA_KEYWORDS: &[&str] = &[
    "abstract", "effect", "else", "extern", "fun", "handle", "handler", "if", "import", "inline", "match", "module", "pub", "return", "struct", "then", "type", "val", "var", "with",
];
pub const KOTLIN_KEYWORDS: &[&str] = &[
    "actual", "abstract", "annotation", "as", "break", "by", "catch", "class", "companion", "const", "constructor", "continue", "crossinline", "data", "delegate", "do", "dynamic", "else", "enum", "expect", "external", "false", "field", "file", "final", "finally", "for", "fun", "get", "if", "import", "in", "infix", "init", "inline", "inner", "internal", "is", "lateinit", "noinline", "null", "object", "open", "operator", "out", "override", "package", "param", "private", "property", "protected", "public", "receiver", "reified", "return", "sealed", "set", "setparam", "super", "suspend", "tailrec", "this", "throw", "true", "try", "typealias", "typeof", "val", "value", "var", "vararg", "when", "where", "while",
];
pub const LEAN_KEYWORDS: &[&str] = &[
    "axiom", "by", "class", "constant", "def", "else", "example", "export", "have", "if", "import", "in", "inductive", "instance", "lemma", "let", "match", "namespace", "open", "show", "structure", "then", "theorem", "universe", "variable", "where", "with",
];
pub const LESS_KEYWORDS: &[&str] = &[
    "and", "default", "each", "else", "extend", "false", "for", "if", "import", "iscolor", "isdefined", "isem", "iskeyword", "isnumber", "ispercentage", "ispixel", "isruleset", "isstring", "isunit", "isurl", "media", "mixin", "not", "plugin", "return", "supports", "true", "when",
];
pub const LIVESCRIPT_KEYWORDS: &[&str] = &[
    "break", "case", "catch", "class", "const", "continue", "debugger", "default", "delete", "do", "else", "fallthrough", "finally", "for", "function", "if", "import", "in", "instanceof", "is", "it", "let", "loop", "match", "new", "of", "return", "switch", "then", "this", "throw", "try", "typeof", "unless", "until", "var", "void", "when", "while", "with", "yield",
];
pub const LLVM_KEYWORDS: &[&str] = &[
    "add", "alloca", "and", "ashr", "atomicrmw", "bitcast", "br", "call", "cmpxchg", "constant", "datalayout", "declare", "define", "eq", "exact", "extractelement", "extractvalue", "fadd", "fcmp", "fdiv", "fence", "fmul", "fneg", "fpext", "fptosi", "fptoui", "fptrunc", "freeze", "frem", "fsub", "getelementptr", "global", "icmp", "indirectbr", "insertelement", "insertvalue", "inttoptr", "invoke", "landingpad", "load", "lshr", "metadata", "mul", "ne", "or", "phi", "private", "ptrtoint", "resume", "ret", "sdiv", "select", "sext", "shl", "shufflevector", "sitofp", "srem", "store", "sub", "switch", "target", "triple", "trunc", "type", "udiv", "uitofp", "unreachable", "urem", "va_arg", "void", "volatile", "xor", "zeroinitializer",
];
pub const LOGTALK_KEYWORDS: &[&str] = &[
    "alias", "category", "end_category", "end_object", "end_protocol", "extends", "implements", "imports", "info", "initialization", "instantiates", "object", "private", "protected", "protocol", "public", "specializes", "use_module", "uses",
];
pub const LUA_KEYWORDS: &[&str] = &[
    "and", "break", "do", "else", "elseif", "end", "false", "for", "function", "goto", "if", "in", "local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while",
];
pub const MAKEFILE_KEYWORDS: &[&str] = &[
    "define", "else", "endef", "endif", "export", "if", "ifdef", "ifeq", "ifndef", "ifneq", "include", "override", "private", "sinclude", "undefine", "unexport", "vpath",
];
pub const MATLAB_KEYWORDS: &[&str] = &[
    "break", "case", "catch", "classdef", "continue", "else", "elseif", "end", "for", "function", "global", "if", "otherwise", "parfor", "persistent", "return", "spmd", "switch", "try", "while",
];
pub const MESON_KEYWORDS: &[&str] = &[
    "and", "assert", "benchmark", "break", "continue", "custom_target", "dependency", "elif", "else", "endif", "error", "executable", "false", "find_program", "foreach", "generator", "if", "import", "in", "jar", "message", "not", "option", "or", "project", "run_command", "shared_library", "shared_module", "static_library", "subdir", "subproject", "summary", "test", "true", "vcs_tag", "warning",
];
pub const MLIR_KEYWORDS: &[&str] = &[
    "attributes", "call", "complex", "dense", "f16", "f32", "f64", "func", "i1", "i16", "i32", "i64", "i8", "index", "loc", "memref", "module", "none", "opaque", "return", "sparse", "tensor", "vector",
];
pub const MODELICA_KEYWORDS: &[&str] = &[
    "algorithm", "and", "annotation", "block", "break", "class", "connect", "connector", "constant", "discrete", "each", "else", "elseif", "elsewhen", "encapsulated", "end", "enumeration", "equation", "expandable", "extends", "external", "false", "final", "flow", "for", "function", "if", "import", "in", "initial", "inner", "input", "loop", "model", "not", "operator", "or", "outer", "output", "package", "parameter", "partial", "protected", "public", "pure", "record", "redeclare", "replaceable", "return", "stream", "then", "true", "type", "when", "while", "within",
];
pub const MODULA2_KEYWORDS: &[&str] = &[
    "and", "array", "begin", "by", "case", "const", "definition", "div", "do", "else", "elsif", "end", "exit", "export", "for", "from", "if", "implementation", "import", "in", "loop", "mod", "module", "not", "of", "or", "pointer", "procedure", "qualified", "record", "return", "set", "then", "to", "type", "until", "var", "while", "with",
];
pub const MODULA3_KEYWORDS: &[&str] = &[
    "AND", "ANY", "ARRAY", "AS", "BEGIN", "BITS", "BRANDED", "BY", "CASE", "CONST", "DIV", "DO", "ELSE", "ELSIF", "END", "EVAL", "EXCEPT", "EXCEPTION", "EXIT", "EXPORTS", "FINALLY", "FOR", "FROM", "GENERIC", "IF", "IMPORT", "IN", "INTERFACE", "LOCK", "LOOP", "MOD", "MODULE", "NOT", "OBJECT", "OF", "OR", "OVERRIDES", "PROCEDURE", "RAISE", "RAISES", "READONLY", "RECORD", "REF", "REPEAT", "RETURN", "REVEAL", "ROOT", "SET", "THEN", "TO", "TRY", "TYPE", "TYPECASE", "UNSAFE", "UNTIL", "UNTRACED", "VALUE", "VAR", "WHILE", "WITH",
];
pub const MOJO_KEYWORDS: &[&str] = &[
    "alias", "and", "as", "assert", "async", "await", "break", "case", "catch", "class", "const", "continue", "def", "del", "deref", "elif", "else", "except", "finally", "fn", "for", "from", "global", "if", "import", "in", "is", "lambda", "let", "match", "nonlocal", "not", "or", "pass", "raise", "ref", "return", "struct", "trait", "try", "var", "while", "with", "yield",
];
pub const MOONSCRIPT_KEYWORDS: &[&str] = &[
    "and", "break", "class", "continue", "do", "else", "elseif", "export", "extends", "false", "for", "from", "if", "import", "in", "local", "nil", "not", "or", "return", "super", "switch", "then", "true", "unless", "using", "when", "while", "with",
];
pub const MOVE_LANG_KEYWORDS: &[&str] = &[
    "abort", "as", "break", "const", "continue", "copy", "else", "false", "fun", "has", "if", "let", "loop", "module", "move", "mut", "public", "return", "script", "struct", "true", "use", "while",
];
pub const NICKEL_KEYWORDS: &[&str] = &[
    "default", "doc", "else", "false", "forall", "force", "fun", "if", "import", "in", "let", "match", "null", "optional", "priority", "rec", "then", "true",
];
pub const NIM_KEYWORDS: &[&str] = &[
    "addr", "and", "as", "asm", "bind", "block", "break", "case", "cast", "concept", "const", "continue", "converter", "defer", "discard", "distinct", "div", "do", "elif", "else", "end", "enum", "except", "export", "finally", "for", "from", "func", "if", "import", "in", "include", "interface", "is", "isnot", "iterator", "let", "macro", "method", "mixin", "mod", "nil", "not", "notin", "of", "or", "out", "proc", "ptr", "raise", "ref", "return", "shl", "shr", "static", "template", "try", "type", "using", "var", "when", "while", "xor", "yield",
];
pub const NIX_KEYWORDS: &[&str] = &[
    "assert", "else", "if", "in", "inherit", "let", "or", "rec", "then", "with",
];
pub const OBERON_KEYWORDS: &[&str] = &[
    "ARRAY", "BEGIN", "BY", "CASE", "CONST", "DIV", "DO", "ELSE", "ELSIF", "END", "EXIT", "FOR", "IF", "IMPORT", "IN", "IS", "LOOP", "MOD", "MODULE", "NIL", "OF", "OR", "POINTER", "PROCEDURE", "RECORD", "REPEAT", "RETURN", "THEN", "TO", "TYPE", "UNTIL", "VAR", "WHILE", "WITH",
];
pub const OBJC_KEYWORDS: &[&str] = &[
    "auto", "bool", "break", "case", "char", "class", "const", "continue", "default", "do", "double", "else", "enum", "extern", "float", "for", "goto", "id", "if", "imp", "instancetype", "int", "long", "nil", "no", "register", "return", "sel", "self", "short", "signed", "sizeof", "static", "struct", "super", "switch", "typedef", "union", "unsigned", "void", "volatile", "while", "yes",
];
pub const OBJCPP_KEYWORDS: &[&str] = &[
    "auto", "autoreleasepool", "bool", "break", "case", "catch", "char", "class", "const", "constexpr", "continue", "decltype", "default", "delete", "do", "double", "dynamic", "dynamic_cast", "else", "end", "enum", "explicit", "export", "extern", "false", "finally", "float", "for", "friend", "goto", "if", "implementation", "import", "inline", "int", "interface", "long", "mutable", "namespace", "new", "noexcept", "nullptr", "operator", "optional", "package", "private", "property", "protected", "protocol", "public", "reinterpret_cast", "required", "return", "selector", "short", "signed", "sizeof", "static", "static_assert", "static_cast", "struct", "switch", "synthesize", "template", "this", "thread_local", "throw", "true", "try", "typedef", "typeid", "typename", "union", "unsigned", "using", "virtual", "void", "volatile", "while",
];
pub const OCAML_KEYWORDS: &[&str] = &[
    "and", "as", "asr", "assert", "begin", "class", "constraint", "do", "done", "downto", "else", "end", "exception", "external", "false", "for", "fun", "function", "functor", "if", "in", "include", "inherit", "initializer", "land", "lazy", "let", "lor", "lsl", "lsr", "lxor", "match", "method", "mod", "module", "mutable", "new", "nonrec", "object", "of", "open", "or", "private", "rec", "sig", "struct", "then", "to", "true", "try", "type", "val", "virtual", "when", "while", "with",
];
pub const ODIN_KEYWORDS: &[&str] = &[
    "asm", "auto_cast", "bit_field", "bit_set", "break", "case", "cast", "context", "continue", "defer", "distinct", "do", "dynamic", "else", "enum", "fallthrough", "for", "foreign", "if", "import", "in", "map", "matrix", "not_in", "or_break", "or_continue", "or_else", "or_return", "package", "proc", "return", "struct", "switch", "transmute", "typeid", "union", "using", "when", "where",
];
pub const OPENCL_KEYWORDS: &[&str] = &[
    "barrier", "break", "constant", "continue", "do", "else", "event_t", "for", "global", "if", "image2d_t", "kernel", "local", "pipe", "private", "read_only", "read_write", "return", "sampler_t", "sizeof", "struct", "typedef", "union", "while", "write_only",
];
pub const OPENSCAD_KEYWORDS: &[&str] = &[
    "concat", "each", "else", "false", "for", "function", "if", "include", "let", "module", "true", "undef", "use", "version",
];
pub const P4_KEYWORDS: &[&str] = &[
    "action", "apply", "bit", "control", "default", "else", "error", "header", "if", "in", "inout", "out", "package", "parser", "return", "select", "state", "struct", "switch", "table", "transition", "typedef",
];
pub const PACT_KEYWORDS: &[&str] = &[
    "bind", "compose", "const", "create", "defcap", "defconst", "defpact", "defschema", "deftable", "defun", "enforce", "format", "if", "implements", "insert", "interface", "keys", "let", "module", "read", "require", "step", "update", "use", "with", "write",
];
pub const PASCAL_KEYWORDS: &[&str] = &[
    "and", "array", "as", "asm", "begin", "case", "class", "const", "constructor", "destructor", "div", "do", "downto", "else", "end", "except", "exports", "file", "finalization", "finally", "for", "function", "goto", "if", "implementation", "in", "inherited", "initialization", "inline", "interface", "is", "label", "library", "mod", "nil", "not", "object", "of", "on", "operator", "or", "packed", "procedure", "program", "property", "raise", "record", "repeat", "resourcestring", "set", "shl", "shr", "string", "then", "threadvar", "to", "try", "type", "unit", "until", "uses", "var", "while", "with", "xor",
];
pub const PAWN_KEYWORDS: &[&str] = &[
    "assert", "break", "case", "const", "continue", "default", "do", "else", "enum", "exit", "for", "forward", "goto", "if", "native", "new", "operator", "public", "return", "sizeof", "sleep", "state", "static", "stock", "switch", "tagof", "while",
];
pub const PERL_KEYWORDS: &[&str] = &[
    "if", "elsif", "else", "unless", "while", "until", "for", "foreach", "do", "continue", "last", "next", "redo", "goto", "return", "sub", "my", "our", "state", "local", "use", "no", "require", "package", "eval", "die", "warn", "exit", "given", "when", "default", "and", "or", "not", "xor", "eq", "ne", "lt", "gt", "le", "ge", "cmp", "undef", "defined", "bless", "ref", "print", "printf", "say", "map", "grep", "sort", "split", "join", "push", "pop", "shift", "unshift", "splice", "keys", "values", "each", "exists", "delete", "open", "close", "read", "write", "BEGIN", "END", "CHECK", "INIT", "UNITCHECK",
];
pub const PHP_KEYWORDS: &[&str] = &[
    "abstract", "and", "array", "as", "break", "callable", "case", "catch", "class", "clone", "const", "continue", "declare", "default", "die", "do", "echo", "else", "elseif", "empty", "enddeclare", "endfor", "endforeach", "endif", "endswitch", "endwhile", "eval", "exit", "extends", "final", "finally", "fn", "for", "foreach", "function", "global", "goto", "if", "implements", "include", "include_once", "instanceof", "insteadof", "interface", "isset", "list", "match", "namespace", "new", "or", "print", "private", "protected", "public", "readonly", "require", "require_once", "return", "static", "switch", "throw", "trait", "try", "unset", "use", "var", "while", "xor", "yield",
];
pub const PIKE_KEYWORDS: &[&str] = &[
    "break", "case", "catch", "class", "constant", "continue", "default", "do", "else", "for", "foreach", "gauge", "if", "import", "inherit", "inline", "nomask", "private", "protected", "public", "return", "static", "switch", "typeof", "while",
];
pub const PONY_KEYWORDS: &[&str] = &[
    "None", "actor", "as", "be", "box", "break", "class", "compile_error", "consume", "continue", "delegate", "digestof", "do", "else", "elseif", "embed", "end", "error", "false", "for", "fun", "if", "ifdef", "iff", "in", "interface", "is", "iso", "lambda", "let", "match", "new", "not", "object", "primitive", "recover", "ref", "repeat", "restart", "return", "struct", "tag", "then", "this", "trait", "trn", "true", "try", "type", "until", "use", "val", "var", "where", "while", "with",
];
pub const POSTSCRIPT_KEYWORDS: &[&str] = &[
    "abs", "add", "and", "atan", "bind", "ceiling", "clear", "copy", "cos", "count", "def", "div", "dup", "eq", "exch", "exec", "exit", "exp", "floor", "for", "ge", "gt", "idiv", "if", "ifelse", "index", "le", "ln", "log", "loop", "lt", "mod", "mul", "ne", "neg", "not", "or", "pop", "repeat", "roll", "round", "showpage", "sin", "sqrt", "stop", "stopped", "sub", "truncate", "xor",
];
pub const POWERSHELL_KEYWORDS: &[&str] = &[
    "begin", "break", "catch", "class", "clean", "continue", "data", "do", "dynamicparam", "else", "elseif", "end", "enum", "exit", "filter", "finally", "for", "foreach", "from", "function", "hidden", "if", "in", "inlinescript", "parallel", "param", "process", "return", "sequence", "static", "switch", "throw", "trap", "try", "until", "using", "var", "while", "workflow",
];
pub const PRISMA_KEYWORDS: &[&str] = &[
    "BigInt", "Boolean", "Bytes", "DateTime", "Decimal", "Float", "Int", "Json", "String", "Unsupported", "datasource", "enum", "env", "false", "generator", "model", "true", "type", "view",
];
pub const PROCESSING_KEYWORDS: &[&str] = &[
    "boolean", "break", "byte", "case", "catch", "char", "class", "color", "continue", "default", "do", "double", "draw", "else", "extends", "final", "finally", "float", "for", "if", "implements", "import", "int", "interface", "long", "new", "private", "protected", "public", "return", "setup", "size", "static", "super", "switch", "this", "throw", "try", "void", "while",
];
pub const PROLOG_KEYWORDS: &[&str] = &[
    "abolish", "asserta", "assertz", "call", "catch", "discontiguous", "dynamic", "export", "fail", "false", "include", "initialization", "is", "module", "multifile", "not", "once", "repeat", "retract", "retractall", "throw", "true", "use_module",
];
pub const PROTOBUF_KEYWORDS: &[&str] = &[
    "enum", "extend", "extensions", "import", "message", "oneof", "option", "optional", "package", "public", "repeated", "required", "reserved", "returns", "rpc", "service", "syntax", "to", "weak",
];
pub const PRQL_KEYWORDS: &[&str] = &[
    "aggregate", "append", "case", "derive", "filter", "from", "func", "group", "intersect", "into", "join", "let", "loop", "prql", "remove", "select", "sort", "table", "take", "window",
];
pub const PURESCRIPT_KEYWORDS: &[&str] = &[
    "ado", "as", "case", "class", "data", "derive", "do", "else", "forall", "foreign", "hiding", "if", "import", "in", "infix", "infixl", "infixr", "instance", "let", "module", "newtype", "of", "then", "type", "where",
];
pub const PYTHON_KEYWORDS: &[&str] = &[
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "case", "class", "continue", "def", "del", "elif", "else", "except", "finally", "for", "from", "global", "if", "import", "in", "is", "lambda", "match", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while", "with", "yield",
];
pub const Q_KEYWORDS: &[&str] = &[
    "bin", "by", "delete", "do", "each", "exec", "from", "get", "if", "in", "insert", "like", "over", "peach", "scan", "select", "set", "update", "upsert", "where", "while", "within",
];
pub const QML_KEYWORDS: &[&str] = &[
    "as", "break", "case", "catch", "class", "const", "continue", "debugger", "default", "delete", "do", "else", "enum", "export", "extends", "false", "finally", "for", "function", "if", "import", "in", "instanceof", "let", "new", "null", "pragma", "property", "readonly", "required", "return", "signal", "static", "super", "switch", "this", "throw", "true", "try", "typeof", "var", "void", "while", "with", "yield",
];
pub const R_KEYWORDS: &[&str] = &[
    "FALSE", "Inf", "NA", "NaN", "NA_character_", "NA_complex_", "NA_integer_", "NA_real_", "NULL", "TRUE", "break", "else", "for", "function", "if", "in", "next", "repeat", "while",
];
pub const RACKET_KEYWORDS: &[&str] = &[
    "and", "cond", "define", "else", "if", "lambda", "let", "match", "module", "or", "provide", "require", "struct", "unless", "when",
];
pub const RAKU_KEYWORDS: &[&str] = &[
    "class", "default", "else", "elsif", "for", "given", "has", "if", "import", "loop", "method", "module", "my", "need", "our", "package", "return", "role", "sub", "unless", "until", "use", "when", "while",
];
pub const REBOL_KEYWORDS: &[&str] = &[
    "break", "case", "collect", "compose", "does", "either", "exit", "forall", "foreach", "func", "function", "has", "if", "keep", "loop", "make", "reduce", "repeat", "return", "switch", "until", "while",
];
pub const RED_KEYWORDS: &[&str] = &[
    "break", "collect", "compose", "continue", "does", "either", "exit", "forall", "foreach", "func", "function", "has", "if", "keep", "loop", "make", "reduce", "repeat", "return", "routine", "until", "while",
];
pub const REXX_KEYWORDS: &[&str] = &[
    "address", "arg", "call", "do", "drop", "else", "end", "exit", "if", "interpret", "iterate", "leave", "nop", "numeric", "options", "otherwise", "parse", "procedure", "pull", "push", "queue", "return", "say", "select", "signal", "then", "trace", "when",
];
pub const RON_KEYWORDS: &[&str] = &[
    "None", "Some", "enable", "false", "inf", "nan", "true",
];
pub const RUBY_KEYWORDS: &[&str] = &[
    "alias", "and", "begin", "break", "case", "class", "def", "defined", "do", "else", "elsif", "end", "ensure", "false", "for", "if", "in", "module", "next", "nil", "not", "or", "redo", "rescue", "retry", "return", "self", "super", "then", "true", "undef", "unless", "until", "when", "while", "yield", "__ENCODING__", "__FILE__", "__LINE__",
];
pub const RUST_KEYWORDS: &[&str] = &[
    "Self", "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "crate", "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl", "in", "let", "loop", "macro", "macro_rules", "match", "mod", "move", "mut", "override", "priv", "pub", "raw", "ref", "return", "self", "static", "struct", "super", "trait", "true", "try", "type", "typeof", "union", "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
];
pub const SASS_KEYWORDS: &[&str] = &[
    "content", "debug", "each", "else", "error", "extend", "for", "forward", "function", "if", "import", "include", "mixin", "return", "use", "warn", "while",
];
pub const SCALA_KEYWORDS: &[&str] = &[
    "abstract", "as", "case", "catch", "class", "def", "derives", "do", "else", "end", "enum", "export", "extends", "extension", "false", "final", "finally", "for", "forSome", "given", "if", "implicit", "import", "inline", "lazy", "match", "new", "null", "object", "opaque", "open", "override", "package", "private", "protected", "return", "sealed", "super", "then", "this", "throw", "trait", "transparent", "true", "try", "type", "using", "val", "var", "while", "with", "yield",
];
pub const SCHEME_KEYWORDS: &[&str] = &[
    "and", "begin", "case", "cond", "define", "delay", "do", "force", "if", "lambda", "let", "letrec", "module", "or", "parameterize", "provide", "quasiquote", "quote", "require", "syntax", "unless", "unquote", "when",
];
pub const SHEN_KEYWORDS: &[&str] = &[
    "and", "cond", "datatype", "define", "defmacro", "defprolog", "do", "error", "freeze", "if", "input", "let", "load", "not", "or", "output", "package", "profile", "synonyms", "thaw", "time", "type", "where",
];
pub const SLANG_KEYWORDS: &[&str] = &[
    "break", "case", "class", "const", "continue", "default", "discard", "do", "else", "enum", "extension", "for", "func", "generic", "if", "import", "in", "inout", "interface", "internal", "let", "module", "out", "parameter", "private", "public", "return", "static", "struct", "switch", "typealias", "typedef", "uniform", "var", "where", "while",
];
pub const SMALLTALK_KEYWORDS: &[&str] = &[
    "false", "nil", "self", "super", "thisContext", "true",
];
pub const SMITHY_KEYWORDS: &[&str] = &[
    "apply", "bigDecimal", "bigInteger", "blob", "boolean", "byte", "document", "double", "enum", "false", "float", "intEnum", "integer", "list", "long", "map", "metadata", "namespace", "null", "operation", "resource", "service", "short", "string", "structure", "timestamp", "true", "union", "use",
];
pub const SML_KEYWORDS: &[&str] = &[
    "abstype", "and", "andalso", "as", "case", "datatype", "do", "else", "end", "eqtype", "exception", "fn", "fun", "functor", "handle", "if", "in", "include", "infix", "infixr", "let", "local", "nonfix", "of", "op", "open", "orelese", "raise", "rec", "sharing", "sig", "signature", "struct", "structure", "then", "type", "val", "where", "while", "with", "withtype",
];
pub const SOLIDITY_KEYWORDS: &[&str] = &[
    "abstract", "address", "anonymous", "as", "assembly", "bool", "break", "bytes", "calldata", "catch", "constant", "constructor", "continue", "contract", "delete", "do", "else", "emit", "enum", "event", "external", "fallback", "false", "for", "function", "if", "immutable", "import", "indexed", "interface", "internal", "is", "library", "mapping", "memory", "modifier", "new", "override", "payable", "pragma", "private", "public", "pure", "receive", "return", "returns", "revert", "storage", "string", "struct", "super", "this", "throw", "true", "try", "type", "unchecked", "using", "view", "virtual", "while",
];
pub const SPARQL_KEYWORDS: &[&str] = &[
    "as", "ask", "base", "bind", "by", "construct", "describe", "distinct", "filter", "from", "graph", "group", "having", "limit", "named", "offset", "optional", "order", "prefix", "reduced", "select", "service", "union", "values", "where",
];
pub const SPICE_KEYWORDS: &[&str] = &[
    "ac", "alter", "dc", "disto", "ends", "global", "ic", "include", "lib", "meas", "model", "noise", "op", "options", "param", "plot", "print", "probe", "pz", "sens", "step", "subckt", "temp", "tf", "tran",
];
pub const SQL_KEYWORDS: &[&str] = &[
    "all", "alter", "and", "any", "as", "asc", "begin", "between", "by", "cascade", "case", "cast", "check", "coalesce", "collate", "commit", "constraint", "create", "cross", "database", "declare", "default", "delete", "desc", "distinct", "drop", "else", "end", "except", "exec", "execute", "exists", "false", "fetch", "first", "for", "foreign", "from", "full", "function", "grant", "group", "having", "if", "in", "index", "inner", "insert", "intersect", "into", "is", "join", "key", "left", "like", "limit", "natural", "next", "not", "null", "offset", "on", "only", "or", "order", "outer", "over", "partition", "primary", "procedure", "recursive", "references", "replace", "return", "returns", "revoke", "right", "rollback", "row", "rows", "schema", "select", "set", "some", "table", "then", "to", "transaction", "trigger", "true", "truncate", "union", "unique", "update", "values", "view", "when", "where", "window", "with",
];
pub const STAN_KEYWORDS: &[&str] = &[
    "array", "break", "continue", "data", "else", "false", "for", "functions", "generated", "if", "in", "int", "matrix", "model", "parameters", "print", "quantities", "real", "reject", "return", "target", "then", "transformed", "true", "until", "vector", "void", "while",
];
pub const STARLARK_KEYWORDS: &[&str] = &[
    "False", "None", "True", "and", "as", "assert", "break", "continue", "def", "elif", "else", "for", "if", "in", "is", "lambda", "load", "not", "or", "pass", "return", "while",
];
pub const STATA_KEYWORDS: &[&str] = &[
    "append", "args", "assert", "by", "bysort", "capture", "clear", "collapse", "describe", "display", "drop", "else", "exit", "foreach", "forvalues", "generate", "global", "if", "in", "keep", "local", "matrix", "merge", "noisily", "of", "program", "quietly", "regress", "rename", "replace", "reshape", "return", "save", "scalar", "set", "sort", "summarize", "syntax", "tabulate", "tempfile", "tempname", "tempvar", "use", "while",
];
pub const SUPERCOLLIDER_KEYWORDS: &[&str] = &[
    "arg", "arglist", "classvar", "const", "else", "false", "for", "if", "inf", "loop", "nil", "return", "super", "thisFunction", "thisMethod", "thisProcess", "thisThread", "true", "var", "while", "yield",
];
pub const SVELTE_KEYWORDS: &[&str] = &[
    "as", "const", "debug", "each", "else", "html", "if", "key", "let", "render", "snippet", "then",
];
pub const SWIFT_KEYWORDS: &[&str] = &[
    "actor", "any", "as", "associatedtype", "async", "await", "break", "case", "catch", "class", "continue", "default", "defer", "deinit", "do", "else", "enum", "extension", "fallthrough", "false", "fileprivate", "final", "for", "func", "guard", "if", "import", "in", "indirect", "infix", "init", "inout", "internal", "is", "isolated", "lazy", "let", "macro", "mutating", "nil", "nonisolated", "nonmutating", "open", "operator", "optional", "override", "postfix", "precedencegroup", "prefix", "private", "protocol", "public", "repeat", "required", "rethrows", "return", "self", "Self", "some", "static", "struct", "subscript", "super", "switch", "throw", "throws", "true", "try", "typealias", "unowned", "var", "weak", "where", "while",
];
pub const SYSTEMVERILOG_KEYWORDS: &[&str] = &[
    "always", "assign", "begin", "case", "class", "covergroup", "default", "else", "end", "endcase", "endclass", "endfunction", "endmodule", "endpackage", "endtask", "export", "extends", "for", "fork", "function", "if", "import", "initial", "inout", "input", "interface", "join", "module", "output", "package", "parameter", "property", "reg", "return", "task", "typedef", "virtual", "wire",
];
pub const TCL_KEYWORDS: &[&str] = &[
    "after", "append", "apply", "array", "break", "catch", "chan", "clock", "close", "concat", "continue", "dict", "encoding", "eof", "error", "eval", "exec", "exit", "expr", "file", "flush", "for", "foreach", "format", "gets", "glob", "global", "history", "if", "incr", "info", "interp", "join", "lappend", "lassign", "lindex", "linsert", "list", "llength", "lmap", "load", "lrange", "lrepeat", "lreplace", "lreverse", "lsearch", "lset", "lsort", "namespace", "open", "package", "pid", "proc", "puts", "pwd", "read", "regexp", "regsub", "rename", "return", "scan", "seek", "set", "socket", "source", "split", "string", "subst", "switch", "tell", "time", "trace", "unset", "update", "uplevel", "upvar", "variable", "vwait", "while",
];
pub const TEX_KEYWORDS: &[&str] = &[
    "author", "begin", "caption", "cite", "date", "documentclass", "else", "em", "end", "fi", "include", "includegraphics", "input", "item", "label", "ref", "section", "textbf", "textit", "title", "usepackage",
];
pub const THRIFT_KEYWORDS: &[&str] = &[
    "binary", "bool", "byte", "const", "cpp_include", "double", "enum", "exception", "extends", "false", "i16", "i32", "i64", "i8", "include", "list", "map", "namespace", "oneway", "optional", "required", "senum", "service", "set", "string", "struct", "throws", "true", "typedef", "union", "void",
];
pub const TOML_KEYWORDS: &[&str] = &[
    "false", "inf", "nan", "true",
];
pub const TXL_KEYWORDS: &[&str] = &[
    "all", "assert", "by", "comments", "compounds", "construct", "deconstruct", "define", "each", "end", "export", "function", "import", "include", "keys", "match", "replace", "rule", "skipping", "tokens", "where",
];
pub const TYPESCRIPT_KEYWORDS: &[&str] = &[
    "abstract", "any", "as", "asserts", "async", "await", "bigint", "boolean", "break", "case", "catch", "class", "const", "continue", "debugger", "declare", "default", "delete", "do", "else", "enum", "export", "extends", "false", "finally", "for", "function", "get", "global", "if", "implements", "import", "in", "infer", "instanceof", "interface", "intrinsic", "is", "keyof", "let", "module", "namespace", "never", "new", "null", "number", "object", "override", "package", "private", "protected", "public", "readonly", "return", "satisfies", "set", "static", "string", "super", "switch", "symbol", "this", "throw", "true", "try", "type", "typeof", "undefined", "unique", "unknown", "var", "void", "while", "with", "yield",
];
pub const UIUA_KEYWORDS: &[&str] = &[
    "as", "assert", "bind", "break", "catch", "continue", "from", "if", "import", "loop", "module", "struct", "switch", "test", "try", "type",
];
pub const V_KEYWORDS: &[&str] = &[
    "as", "asm", "assert", "atomic", "break", "const", "continue", "defer", "else", "enum", "fn", "for", "go", "goto", "if", "import", "in", "interface", "is", "isreftype", "lock", "match", "module", "mut", "none", "or", "pub", "return", "rlock", "select", "shared", "sizeof", "spawn", "static", "struct", "type", "typeof", "union", "unsafe",
];
pub const VALA_KEYWORDS: &[&str] = &[
    "as", "async", "base", "bool", "break", "case", "catch", "char", "class", "const", "construct", "continue", "default", "delegate", "delete", "do", "double", "dynamic", "else", "ensures", "enum", "errordomain", "extern", "false", "finally", "float", "for", "foreach", "get", "global", "if", "in", "inline", "int", "int16", "int32", "int64", "int8", "interface", "internal", "is", "lock", "long", "namespace", "new", "null", "out", "override", "owned", "params", "private", "protected", "public", "ref", "requires", "return", "sealed", "set", "short", "size_t", "sizeof", "ssize_t", "static", "string", "struct", "switch", "this", "throw", "throws", "true", "try", "typeof", "uchar", "uint", "uint16", "uint32", "uint64", "uint8", "ulong", "unichar", "unowned", "ushort", "using", "var", "virtual", "void", "volatile", "weak", "while", "yield",
];
pub const VBA_KEYWORDS: &[&str] = &[
    "as", "boolean", "call", "case", "cls", "const", "dim", "do", "double", "each", "else", "elseif", "end", "error", "exit", "explicit", "false", "for", "frm", "function", "goto", "if", "in", "integer", "long", "loop", "next", "nothing", "on", "option", "private", "public", "resume", "select", "set", "single", "step", "string", "sub", "then", "to", "true", "until", "variant", "wend", "while", "with",
];
pub const VERILOG_KEYWORDS: &[&str] = &[
    "always", "and", "assign", "begin", "buf", "case", "casex", "casez", "deassign", "default", "defparam", "disable", "edge", "else", "end", "endcase", "endfunction", "endmodule", "endprimitive", "endspecify", "endtable", "endtask", "for", "force", "forever", "fork", "function", "if", "initial", "inout", "input", "join", "module", "nand", "negedge", "nor", "not", "or", "output", "parameter", "posedge", "primitive", "reg", "release", "repeat", "specify", "table", "task", "wait", "while", "wire", "xnor", "xor",
];
pub const VHDL_KEYWORDS: &[&str] = &[
    "abs", "access", "after", "alias", "all", "and", "architecture", "array", "assert", "attribute", "begin", "block", "body", "buffer", "bus", "case", "component", "configuration", "constant", "disconnect", "downto", "else", "elsif", "end", "entity", "exit", "file", "for", "function", "generate", "generic", "group", "guarded", "if", "impure", "in", "inertial", "inout", "is", "label", "library", "linkage", "literal", "loop", "map", "mod", "nand", "new", "next", "nor", "not", "null", "of", "on", "open", "or", "others", "out", "package", "port", "postponed", "procedure", "process", "pure", "range", "record", "register", "reject", "rem", "report", "return", "rol", "ror", "select", "severity", "shared", "signal", "sla", "sll", "sra", "srl", "subtype", "then", "to", "transport", "type", "unaffected", "units", "until", "use", "variable", "wait", "when", "while", "with", "xnor", "xor",
];
pub const VIM_KEYWORDS: &[&str] = &[
    "auto", "autocmd", "break", "call", "catch", "class", "command", "const", "continue", "def", "default", "echo", "echomsg", "else", "elseif", "endclass", "enddef", "endfor", "endfunction", "endif", "endtry", "endwhile", "eval", "export", "final", "finally", "finish", "for", "function", "global", "if", "import", "in", "interface", "let", "lockvar", "lua", "perl", "python", "return", "ruby", "set", "silent", "syntax", "tcl", "throw", "try", "type", "unlockvar", "var", "while",
];
pub const VUE_KEYWORDS: &[&str] = &[
    "component", "computed", "data", "defineComponent", "defineEmits", "defineExpose", "defineModel", "defineOptions", "defineProps", "defineSlots", "inject", "methods", "mounted", "onMounted", "onUnmounted", "onUpdated", "props", "provide", "reactive", "ref", "setup", "template", "toRef", "toRefs", "unmounted", "updated", "useAttrs", "useId", "useModel", "useSlots", "watch", "watchEffect", "watchPostEffect", "watchSyncEffect",
];
pub const VYPER_KEYWORDS: &[&str] = &[
    "assert", "break", "constant", "continue", "def", "elif", "else", "event", "for", "from", "if", "immutable", "implements", "import", "in", "interface", "log", "pass", "public", "raise", "return", "self", "struct",
];
pub const WAT_KEYWORDS: &[&str] = &[
    "block", "br", "call", "data", "drop", "elem", "else", "export", "func", "global", "if", "import", "local", "loop", "memory", "module", "mut", "nop", "offset", "param", "result", "return", "select", "table", "then", "type", "unreachable",
];
pub const WGSL_KEYWORDS: &[&str] = &[
    "alias", "break", "case", "const", "const_assert", "continue", "continuing", "default", "diagnostic", "discard", "else", "enable", "false", "fn", "for", "if", "let", "loop", "override", "requires", "return", "struct", "switch", "true", "var", "while",
];
pub const WIT_KEYWORDS: &[&str] = &[
    "constructor", "enum", "export", "flags", "func", "import", "include", "interface", "package", "record", "resource", "static", "type", "use", "variant", "world",
];
pub const WREN_KEYWORDS: &[&str] = &[
    "as", "break", "class", "construct", "continue", "else", "false", "for", "foreign", "if", "import", "in", "is", "null", "return", "static", "super", "this", "true", "var", "while",
];
pub const XML_KEYWORDS: &[&str] = &[
    "cdata", "doctype", "element", "encoding", "entity", "standalone", "version", "xml",
];
pub const XTEND_KEYWORDS: &[&str] = &[
    "annotation", "as", "case", "catch", "class", "def", "default", "dispatch", "do", "else", "enum", "extends", "extension", "finally", "for", "if", "implements", "import", "instanceof", "interface", "new", "override", "package", "return", "static", "super", "switch", "synchronized", "this", "throw", "try", "typeof", "val", "var", "while",
];
pub const YAML_KEYWORDS: &[&str] = &[
    "false", "no", "null", "off", "on", "true", "yes",
];
pub const ZIG_KEYWORDS: &[&str] = &[
    "addrspace", "align", "allowzero", "and", "anyframe", "anytype", "asm", "break", "callconv", "catch", "comptime", "const", "continue", "defer", "else", "enum", "errdefer", "error", "export", "extern", "fn", "for", "if", "inline", "linksection", "noalias", "noinline", "nosuspend", "opaque", "or", "orelse", "packed", "pub", "resume", "return", "struct", "suspend", "switch", "test", "threadlocal", "try", "union", "unreachable", "var", "volatile", "while",
];

fn spec_abap() -> Spec {
    Spec::new(
        ABAP_KEYWORDS,
        &[(b'"', 4, SpecialAction::LineComment), (b'\'', 5, SpecialAction::Quoted(b'\''))],
        true,
        false,
        false,
        None,
        None,
        Some(handle_star_line_start),
    )
}
fn spec_abnf() -> Spec {
    Spec::new(
        ABNF_KEYWORDS,
        &[(b';', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"'))],
        true,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_actionscript() -> Spec {
    Spec::new(
        ACTIONSCRIPT_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_ada() -> Spec {
    Spec::new(
        ADA_KEYWORDS,
        &[(b'-', 4, SpecialAction::DoubleByteLineComment(b'-')), (b'"', 5, SpecialAction::Quoted(b'"'))],
        true,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_agda() -> Spec {
    Spec::new(
        AGDA_KEYWORDS,
        &[(b'-', 4, SpecialAction::DoubleByteLineComment(b'-')), (b'{', 5, SpecialAction::NestedBlock2(b'-', b'-', b'}')), (b'"', 6, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_al() -> Spec {
    Spec::new(
        AL_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'\'', 5, SpecialAction::Quoted(b'\'')), (b'"', 6, SpecialAction::Quoted(b'"'))],
        true,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_alloy() -> Spec {
    Spec::new(
        ALLOY_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'-', 5, SpecialAction::DoubleByteLineComment(b'-')), (b'"', 6, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_apex() -> Spec {
    Spec::new(
        APEX_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_applescript() -> Spec {
    Spec::new(
        APPLESCRIPT_KEYWORDS,
        &[(b'-', 4, SpecialAction::DoubleByteLineComment(b'-')), (b'(', 5, SpecialAction::NestedBlock2(b'*', b'*', b')')), (b'"', 6, SpecialAction::Quoted(b'"'))],
        true,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_arduino() -> Spec {
    Spec::new(
        ARDUINO_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_assembly() -> Spec {
    Spec::new(
        ASSEMBLY_KEYWORDS,
        &[(b';', 4, SpecialAction::LineComment), (b'#', 5, SpecialAction::Custom), (b'/', 6, SpecialAction::CSlash), (b'"', 7, SpecialAction::Quoted(b'"')), (b'\'', 8, SpecialAction::Quoted(b'\''))],
        true,
        false,
        false,
        Some(handle_assembly_special),
        None,
        None,
    )
}
fn spec_astro() -> Spec {
    Spec::new(
        ASTRO_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'<', 5, SpecialAction::HtmlComment), (b'"', 6, SpecialAction::Quoted(b'"')), (b'\'', 7, SpecialAction::Quoted(b'\'')), (b'`', 8, SpecialAction::Quoted(b'`'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_asymptote() -> Spec {
    Spec::new(
        ASYMPTOTE_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_ats() -> Spec {
    Spec::new(
        ATS_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'(', 5, SpecialAction::NestedBlock2(b'*', b'*', b')')), (b'"', 6, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_autohotkey() -> Spec {
    Spec::new(
        AUTOHOTKEY_KEYWORDS,
        &[(b';', 4, SpecialAction::LineComment), (b'/', 5, SpecialAction::CBlockOnly), (b'"', 6, SpecialAction::Quoted(b'"')), (b'\'', 7, SpecialAction::Quoted(b'\''))],
        true,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_autoit() -> Spec {
    Spec::new(
        AUTOIT_KEYWORDS,
        &[(b';', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        true,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_awk() -> Spec {
    Spec::new(
        AWK_KEYWORDS,
        &[(b'#', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        true,
        false,
        None,
        None,
        None,
    )
}
fn spec_ballerina() -> Spec {
    Spec::new(
        BALLERINA_KEYWORDS,
        &[(b'/', 4, SpecialAction::DoubleByteLineComment(b'/')), (b'#', 5, SpecialAction::LineComment), (b'"', 6, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_bash() -> Spec {
    Spec::new(
        BASH_KEYWORDS,
        &[(b'#', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\'')), (b'`', 7, SpecialAction::Quoted(b'`'))],
        false,
        false,
        false,
        None,
        Some(handle_bash_ident),
        None,
    )
}
fn spec_batch() -> Spec {
    Spec::new(
        BATCH_KEYWORDS,
        &[(b':', 4, SpecialAction::DoubleByteLineComment(b':')), (b'"', 5, SpecialAction::Quoted(b'"')), (b'@', 3, SpecialAction::None), (b'%', 3, SpecialAction::None)],
        true,
        false,
        false,
        None,
        Some(handle_batch_ident),
        Some(handle_batch_line_start),
    )
}
fn spec_bicep() -> Spec {
    Spec::new(
        BICEP_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'\'', 5, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_blitzmax() -> Spec {
    Spec::new(
        BLITZMAX_KEYWORDS,
        &[(b'\'', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"'))],
        true,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_bluespec() -> Spec {
    Spec::new(
        BLUESPEC_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_bqn() -> Spec {
    Spec::new(
        BQN_KEYWORDS,
        &[(b'#', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_c() -> Spec {
    Spec::new(
        C_KEYWORDS,
        &[(b'/', 4, SpecialAction::SplicedCSlash), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::CppApostrophe)],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_cairo() -> Spec {
    Spec::new(
        CAIRO_KEYWORDS,
        &[(b'/', 4, SpecialAction::DoubleByteLineComment(b'/')), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_capnp() -> Spec {
    Spec::new(
        CAPNP_KEYWORDS,
        &[(b'#', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_carp() -> Spec {
    Spec::new(
        CARP_KEYWORDS,
        &[(b';', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_ceylon() -> Spec {
    Spec::new(
        CEYLON_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_chapel() -> Spec {
    Spec::new(
        CHAPEL_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::TripleOrQuoted(b'"')), (b'\'', 6, SpecialAction::TripleOrQuoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_chuck() -> Spec {
    Spec::new(
        CHUCK_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_clarity() -> Spec {
    Spec::new(
        CLARITY_KEYWORDS,
        &[(b';', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_clean() -> Spec {
    Spec::new(
        CLEAN_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_clisp() -> Spec {
    Spec::new(
        CLISP_KEYWORDS,
        &[(b'-', 3, SpecialAction::None), (b'*', 3, SpecialAction::None), (b';', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"')), (b'#', 6, SpecialAction::NestedBlock2(b'|', b'|', b'#'))],
        true,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_clojure() -> Spec {
    Spec::new(
        CLOJURE_KEYWORDS,
        &[(b'-', 3, SpecialAction::None), (b'!', 3, SpecialAction::None), (b'?', 3, SpecialAction::None), (b';', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"')), (b'#', 6, SpecialAction::Custom)],
        false,
        false,
        false,
        Some(handle_clojure_special),
        None,
        None,
    )
}
fn spec_cmake() -> Spec {
    Spec::new(
        CMAKE_KEYWORDS,
        &[(b'#', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"'))],
        true,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_cobol() -> Spec {
    Spec::new(
        COBOL_KEYWORDS,
        &[(b'_', 2, SpecialAction::None), (b'-', 3, SpecialAction::None), (b'*', 4, SpecialAction::Custom), (b'/', 5, SpecialAction::None), (b'"', 6, SpecialAction::Quoted(b'"')), (b'\'', 7, SpecialAction::Quoted(b'\''))],
        true,
        false,
        false,
        Some(handle_cobol_special),
        None,
        Some(handle_cobol_line_start),
    )
}
fn spec_coffeescript() -> Spec {
    Spec::new(
        COFFEESCRIPT_KEYWORDS,
        &[(b'#', 4, SpecialAction::Custom), (b'"', 5, SpecialAction::TripleOrQuoted(b'"')), (b'\'', 6, SpecialAction::TripleOrQuoted(b'\''))],
        false,
        false,
        false,
        Some(handle_coffeescript_special),
        None,
        None,
    )
}
fn spec_cpp() -> Spec {
    Spec::new(
        CPP_KEYWORDS,
        &[(b'/', 4, SpecialAction::SplicedCSlash), (b'"', 5, SpecialAction::Custom), (b'\'', 6, SpecialAction::CppApostrophe)],
        false,
        false,
        false,
        Some(handle_cpp_special),
        None,
        None,
    )
}
fn spec_crystal() -> Spec {
    Spec::new(
        CRYSTAL_KEYWORDS,
        &[(b'#', 4, SpecialAction::LineCommentCur), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_csharp() -> Spec {
    Spec::new(
        CSHARP_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::TripleOrQuoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\'')), (b'@', 7, SpecialAction::Custom), (b'$', 8, SpecialAction::Custom)],
        false,
        false,
        false,
        Some(handle_csharp_special),
        None,
        None,
    )
}
fn spec_css() -> Spec {
    Spec::new(
        CSS_KEYWORDS,
        &[(b'-', 3, SpecialAction::None), (b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        true,
        true,
        false,
        None,
        None,
        None,
    )
}
fn spec_cuda() -> Spec {
    Spec::new(
        CUDA_KEYWORDS,
        &[(b'/', 4, SpecialAction::SplicedCSlash), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_cue() -> Spec {
    Spec::new(
        CUE_KEYWORDS,
        &[(b'/', 4, SpecialAction::DoubleByteLineComment(b'/')), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_cypher() -> Spec {
    Spec::new(
        CYPHER_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        true,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_d() -> Spec {
    Spec::new(
        D_KEYWORDS,
        &[(b'/', 4, SpecialAction::Custom), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\'')), (b'`', 7, SpecialAction::RawQuoted(b'`'))],
        false,
        false,
        false,
        Some(handle_d_special),
        None,
        None,
    )
}
fn spec_dart() -> Spec {
    Spec::new(
        DART_KEYWORDS,
        &[(b'$', 3, SpecialAction::None), (b'r', 7, SpecialAction::Custom), (b'/', 4, SpecialAction::NestedCSlash), (b'"', 5, SpecialAction::TripleOrQuoted(b'"')), (b'\'', 6, SpecialAction::TripleOrQuoted(b'\''))],
        false,
        true,
        false,
        Some(handle_dart_special),
        None,
        None,
    )
}
fn spec_dhall() -> Spec {
    Spec::new(
        DHALL_KEYWORDS,
        &[(b'-', 4, SpecialAction::DoubleByteLineComment(b'-')), (b'{', 5, SpecialAction::NestedBlock2(b'-', b'-', b'}')), (b'"', 6, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_dockerfile() -> Spec {
    Spec::new(
        DOCKERFILE_KEYWORDS,
        &[(b'#', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"'))],
        true,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_dylan() -> Spec {
    Spec::new(
        DYLAN_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        true,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_eiffel() -> Spec {
    Spec::new(
        EIFFEL_KEYWORDS,
        &[(b'-', 4, SpecialAction::DoubleByteLineComment(b'-')), (b'"', 5, SpecialAction::Quoted(b'"'))],
        true,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_elisp() -> Spec {
    Spec::new(
        ELISP_KEYWORDS,
        &[(b';', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_elixir() -> Spec {
    Spec::new(
        ELIXIR_KEYWORDS,
        &[(b'#', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::TripleOrQuoted(b'"')), (b'\'', 6, SpecialAction::TripleOrQuoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_elm() -> Spec {
    Spec::new(
        ELM_KEYWORDS,
        &[(b'-', 4, SpecialAction::DoubleByteLineComment(b'-')), (b'{', 5, SpecialAction::NestedBlock2(b'-', b'-', b'}')), (b'"', 6, SpecialAction::Quoted(b'"')), (b'\'', 7, SpecialAction::CharOrLifetime)],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_erlang() -> Spec {
    Spec::new(
        ERLANG_KEYWORDS,
        &[(b'%', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_factor() -> Spec {
    Spec::new(
        FACTOR_KEYWORDS,
        &[(b'!', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_fantom() -> Spec {
    Spec::new(
        FANTOM_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_fennel() -> Spec {
    Spec::new(
        FENNEL_KEYWORDS,
        &[(b';', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_firrtl() -> Spec {
    Spec::new(
        FIRRTL_KEYWORDS,
        &[(b';', 4, SpecialAction::LineCommentCur), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_fish() -> Spec {
    Spec::new(
        FISH_KEYWORDS,
        &[(b'-', 3, SpecialAction::None), (b'#', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        true,
        false,
        None,
        None,
        None,
    )
}
fn spec_flatbuffers() -> Spec {
    Spec::new(
        FLATBUFFERS_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_forth() -> Spec {
    Spec::new(
        FORTH_KEYWORDS,
        &[(b'\\', 4, SpecialAction::LineComment), (b'(', 5, SpecialAction::BlockUntilByte(b')')), (b'"', 6, SpecialAction::Quoted(b'"'))],
        true,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_fortran() -> Spec {
    Spec::new(
        FORTRAN_KEYWORDS,
        &[(b'!', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        true,
        false,
        false,
        None,
        None,
        Some(handle_fortran_line_start),
    )
}
fn spec_fsharp() -> Spec {
    Spec::new(
        FSHARP_KEYWORDS,
        &[(b'/', 4, SpecialAction::DoubleByteLineComment(b'/')), (b'(', 5, SpecialAction::NestedBlock2(b'*', b'*', b')')), (b'"', 6, SpecialAction::Quoted(b'"')), (b'\'', 7, SpecialAction::CharOrLifetime)],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_gdscript() -> Spec {
    Spec::new(
        GDSCRIPT_KEYWORDS,
        &[(b'#', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::TripleOrQuoted(b'"')), (b'\'', 6, SpecialAction::TripleOrQuoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_gherkin() -> Spec {
    Spec::new(
        GHERKIN_KEYWORDS,
        &[(b'#', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::TripleOrQuoted(b'"'))],
        true,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_gleam() -> Spec {
    Spec::new(
        GLEAM_KEYWORDS,
        &[(b'/', 4, SpecialAction::DoubleByteLineComment(b'/')), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_glsl() -> Spec {
    Spec::new(
        GLSL_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_gnuplot() -> Spec {
    Spec::new(
        GNUPLOT_KEYWORDS,
        &[(b'#', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_go() -> Spec {
    Spec::new(
        GO_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\'')), (b'`', 7, SpecialAction::RawQuoted(b'`'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_grain() -> Spec {
    Spec::new(
        GRAIN_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_graphql() -> Spec {
    Spec::new(
        GRAPHQL_KEYWORDS,
        &[(b'#', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::TripleOrQuoted(b'"'))],
        false,
        true,
        false,
        None,
        None,
        None,
    )
}
fn spec_groovy() -> Spec {
    Spec::new(
        GROOVY_KEYWORDS,
        &[(b'$', 3, SpecialAction::None), (b'/', 4, SpecialAction::SplicedCSlash), (b'"', 5, SpecialAction::TripleOrQuoted(b'"')), (b'\'', 6, SpecialAction::TripleOrQuoted(b'\'')), (b'#', 7, SpecialAction::LineComment)],
        false,
        true,
        false,
        None,
        None,
        None,
    )
}
fn spec_hare() -> Spec {
    Spec::new(
        HARE_KEYWORDS,
        &[(b'/', 4, SpecialAction::DoubleByteLineComment(b'/')), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_haskell() -> Spec {
    Spec::new(
        HASKELL_KEYWORDS,
        &[(b'-', 4, SpecialAction::DoubleByteLineComment(b'-')), (b'{', 5, SpecialAction::NestedBlock2(b'-', b'-', b'}')), (b'"', 6, SpecialAction::Quoted(b'"')), (b'\'', 7, SpecialAction::CharOrLifetime)],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_haxe() -> Spec {
    Spec::new(
        HAXE_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_hcl() -> Spec {
    Spec::new(
        HCL_KEYWORDS,
        &[(b'-', 3, SpecialAction::None), (b'#', 4, SpecialAction::LineComment), (b'/', 5, SpecialAction::CSlash), (b'"', 6, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_hlsl() -> Spec {
    Spec::new(
        HLSL_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_holyc() -> Spec {
    Spec::new(
        HOLYC_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_html() -> Spec {
    Spec::new(
        HTML_KEYWORDS,
        &[(b'-', 3, SpecialAction::None), (b'<', 4, SpecialAction::HtmlComment), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        true,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_hy() -> Spec {
    Spec::new(
        HY_KEYWORDS,
        &[(b';', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_idris() -> Spec {
    Spec::new(
        IDRIS_KEYWORDS,
        &[(b'-', 4, SpecialAction::DoubleByteLineComment(b'-')), (b'{', 5, SpecialAction::NestedBlock2(b'-', b'-', b'}')), (b'"', 6, SpecialAction::Quoted(b'"')), (b'\'', 7, SpecialAction::CharOrLifetime)],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_io() -> Spec {
    Spec::new(
        IO_KEYWORDS,
        &[(b'#', 4, SpecialAction::LineComment), (b'/', 5, SpecialAction::CSlash), (b'"', 6, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_j_lang() -> Spec {
    Spec::new(
        J_LANG_KEYWORDS,
        &[(b'\'', 4, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        Some(handle_j_lang_ident),
        None,
    )
}
fn spec_janet() -> Spec {
    Spec::new(
        JANET_KEYWORDS,
        &[(b'#', 4, SpecialAction::LineCommentCur), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_java() -> Spec {
    Spec::new(
        JAVA_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::TripleOrQuoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_javascript() -> Spec {
    Spec::new(
        JAVASCRIPT_KEYWORDS,
        &[(b'$', 3, SpecialAction::None), (b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\'')), (b'`', 7, SpecialAction::None)],
        false,
        true,
        true,
        None,
        None,
        None,
    )
}
fn spec_json() -> Spec {
    Spec::new(
        JSON_KEYWORDS,
        &[(b'"', 4, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_jsonnet() -> Spec {
    Spec::new(
        JSONNET_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'#', 5, SpecialAction::LineComment), (b'"', 6, SpecialAction::Quoted(b'"')), (b'\'', 7, SpecialAction::Quoted(b'\''))],
        false,
        true,
        false,
        None,
        None,
        None,
    )
}
fn spec_julia() -> Spec {
    Spec::new(
        JULIA_KEYWORDS,
        &[(b'#', 4, SpecialAction::Custom), (b'"', 5, SpecialAction::TripleOrQuoted(b'"')), (b'\'', 6, SpecialAction::CharOrLifetime)],
        false,
        false,
        false,
        Some(handle_julia_special),
        None,
        None,
    )
}
fn spec_just() -> Spec {
    Spec::new(
        JUST_KEYWORDS,
        &[(b'#', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::TripleOrQuoted(b'"')), (b'\'', 6, SpecialAction::TripleOrQuoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_kdl() -> Spec {
    Spec::new(
        KDL_KEYWORDS,
        &[(b'/', 4, SpecialAction::NestedCSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        Some(handle_kdl_ident),
        None,
    )
}
fn spec_koka() -> Spec {
    Spec::new(
        KOKA_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_kotlin() -> Spec {
    Spec::new(
        KOTLIN_KEYWORDS,
        &[(b'/', 4, SpecialAction::NestedCSlash), (b'"', 5, SpecialAction::TripleOrQuoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_lean() -> Spec {
    Spec::new(
        LEAN_KEYWORDS,
        &[(b'-', 4, SpecialAction::DoubleByteLineComment(b'-')), (b'/', 5, SpecialAction::NestedBlock2(b'-', b'-', b'/')), (b'"', 6, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_less() -> Spec {
    Spec::new(
        LESS_KEYWORDS,
        &[(b'-', 3, SpecialAction::None), (b'@', 3, SpecialAction::None), (b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        Some(handle_at_prefix_ident),
        None,
    )
}
fn spec_livescript() -> Spec {
    Spec::new(
        LIVESCRIPT_KEYWORDS,
        &[(b'#', 4, SpecialAction::LineComment), (b'/', 5, SpecialAction::CSlash), (b'"', 6, SpecialAction::Quoted(b'"')), (b'\'', 7, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_llvm() -> Spec {
    Spec::new(
        LLVM_KEYWORDS,
        &[(b'.', 3, SpecialAction::None), (b';', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_logtalk() -> Spec {
    Spec::new(
        LOGTALK_KEYWORDS,
        &[(b'%', 4, SpecialAction::LineComment), (b'/', 5, SpecialAction::CSlash), (b'"', 6, SpecialAction::Quoted(b'"')), (b'\'', 7, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_lua() -> Spec {
    Spec::new(
        LUA_KEYWORDS,
        &[(b'-', 4, SpecialAction::Custom), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\'')), (b'[', 7, SpecialAction::Custom)],
        false,
        false,
        false,
        Some(handle_lua_special),
        None,
        None,
    )
}
fn spec_makefile() -> Spec {
    Spec::new(
        MAKEFILE_KEYWORDS,
        &[(b'-', 3, SpecialAction::None), (b'#', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_matlab() -> Spec {
    Spec::new(
        MATLAB_KEYWORDS,
        &[(b'%', 4, SpecialAction::Custom), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Custom)],
        false,
        false,
        false,
        Some(handle_matlab_special),
        None,
        None,
    )
}
fn spec_meson() -> Spec {
    Spec::new(
        MESON_KEYWORDS,
        &[(b'#', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::TripleOrQuoted(b'"')), (b'\'', 6, SpecialAction::TripleOrQuoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_mlir() -> Spec {
    Spec::new(
        MLIR_KEYWORDS,
        &[(b'/', 4, SpecialAction::DoubleByteLineComment(b'/')), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_modelica() -> Spec {
    Spec::new(
        MODELICA_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_modula2() -> Spec {
    Spec::new(
        MODULA2_KEYWORDS,
        &[(b'(', 4, SpecialAction::NestedBlock2(b'*', b'*', b')')), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        true,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_modula3() -> Spec {
    Spec::new(
        MODULA3_KEYWORDS,
        &[(b'(', 4, SpecialAction::NestedBlock2(b'*', b'*', b')')), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_mojo() -> Spec {
    Spec::new(
        MOJO_KEYWORDS,
        &[(b'#', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::TripleOrQuoted(b'"')), (b'\'', 6, SpecialAction::TripleOrQuoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_moonscript() -> Spec {
    Spec::new(
        MOONSCRIPT_KEYWORDS,
        &[(b'-', 4, SpecialAction::DoubleByteLineComment(b'-')), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_move_lang() -> Spec {
    Spec::new(
        MOVE_LANG_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_nickel() -> Spec {
    Spec::new(
        NICKEL_KEYWORDS,
        &[(b'#', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_nim() -> Spec {
    Spec::new(
        NIM_KEYWORDS,
        &[(b'#', 4, SpecialAction::Custom), (b'"', 5, SpecialAction::TripleOrQuoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        Some(handle_nim_special),
        None,
        None,
    )
}
fn spec_nix() -> Spec {
    Spec::new(
        NIX_KEYWORDS,
        &[(b'-', 3, SpecialAction::None), (b'#', 4, SpecialAction::LineComment), (b'/', 5, SpecialAction::CBlockOnly), (b'"', 6, SpecialAction::Quoted(b'"')), (b'\'', 7, SpecialAction::Custom)],
        false,
        false,
        false,
        Some(handle_nix_special),
        None,
        None,
    )
}
fn spec_oberon() -> Spec {
    Spec::new(
        OBERON_KEYWORDS,
        &[(b'(', 4, SpecialAction::NestedBlock2(b'*', b'*', b')')), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_objc() -> Spec {
    Spec::new(
        OBJC_KEYWORDS,
        &[(b'@', 3, SpecialAction::None), (b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        true,
        false,
        false,
        None,
        Some(handle_at_prefix_ident),
        None,
    )
}
fn spec_objcpp() -> Spec {
    Spec::new(
        OBJCPP_KEYWORDS,
        &[(b'@', 3, SpecialAction::None), (b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        Some(handle_at_prefix_ident),
        None,
    )
}
fn spec_ocaml() -> Spec {
    Spec::new(
        OCAML_KEYWORDS,
        &[(b'(', 4, SpecialAction::NestedBlock2(b'*', b'*', b')')), (b'{', 7, SpecialAction::Custom), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::CharOrLifetime)],
        false,
        false,
        false,
        Some(handle_ocaml_special),
        None,
        None,
    )
}
fn spec_odin() -> Spec {
    Spec::new(
        ODIN_KEYWORDS,
        &[(b'/', 4, SpecialAction::NestedCSlash), (b'"', 5, SpecialAction::TripleOrQuoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\'')), (b'`', 7, SpecialAction::RawQuoted(b'`'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_opencl() -> Spec {
    Spec::new(
        OPENCL_KEYWORDS,
        &[(b'/', 4, SpecialAction::SplicedCSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_openscad() -> Spec {
    Spec::new(
        OPENSCAD_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_p4() -> Spec {
    Spec::new(
        P4_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_pact() -> Spec {
    Spec::new(
        PACT_KEYWORDS,
        &[(b';', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_pascal() -> Spec {
    Spec::new(
        PASCAL_KEYWORDS,
        &[(b'/', 4, SpecialAction::DoubleByteLineComment(b'/')), (b'{', 5, SpecialAction::BlockUntilByte(b'}')), (b'(', 6, SpecialAction::Block2(b'*', b'*', b')')), (b'\'', 7, SpecialAction::Quoted(b'\''))],
        true,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_pawn() -> Spec {
    Spec::new(
        PAWN_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_perl() -> Spec {
    Spec::new(
        PERL_KEYWORDS,
        &[(b'#', 4, SpecialAction::Custom), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\'')), (b'`', 7, SpecialAction::Quoted(b'`'))],
        false,
        false,
        false,
        Some(handle_perl_special),
        Some(handle_perl_ident),
        Some(handle_perl_line_start),
    )
}
fn spec_php() -> Spec {
    Spec::new(
        PHP_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'#', 5, SpecialAction::LineComment), (b'"', 6, SpecialAction::Quoted(b'"')), (b'\'', 7, SpecialAction::Quoted(b'\'')), (b'`', 8, SpecialAction::Quoted(b'`'))],
        true,
        false,
        false,
        None,
        Some(handle_php_ident),
        None,
    )
}
fn spec_pike() -> Spec {
    Spec::new(
        PIKE_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_pony() -> Spec {
    Spec::new(
        PONY_KEYWORDS,
        &[(b'/', 4, SpecialAction::NestedCSlash), (b'"', 5, SpecialAction::TripleOrQuoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_postscript() -> Spec {
    Spec::new(
        POSTSCRIPT_KEYWORDS,
        &[(b'%', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"')), (b'(', 6, SpecialAction::Custom)],
        false,
        false,
        false,
        Some(handle_postscript_special),
        None,
        None,
    )
}
fn spec_powershell() -> Spec {
    Spec::new(
        POWERSHELL_KEYWORDS,
        &[(b'-', 3, SpecialAction::None), (b'#', 4, SpecialAction::LineComment), (b'<', 5, SpecialAction::Block2(b'#', b'#', b'>')), (b'"', 6, SpecialAction::Quoted(b'"')), (b'\'', 7, SpecialAction::Quoted(b'\''))],
        true,
        true,
        false,
        None,
        None,
        None,
    )
}
fn spec_prisma() -> Spec {
    Spec::new(
        PRISMA_KEYWORDS,
        &[(b'/', 4, SpecialAction::DoubleByteLineComment(b'/')), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_processing() -> Spec {
    Spec::new(
        PROCESSING_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_prolog() -> Spec {
    Spec::new(
        PROLOG_KEYWORDS,
        &[(b'%', 4, SpecialAction::LineComment), (b'/', 5, SpecialAction::CSlash), (b'"', 6, SpecialAction::Quoted(b'"')), (b'\'', 7, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_protobuf() -> Spec {
    Spec::new(
        PROTOBUF_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_prql() -> Spec {
    Spec::new(
        PRQL_KEYWORDS,
        &[(b'#', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::TripleOrQuoted(b'"')), (b'\'', 6, SpecialAction::TripleOrQuoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_purescript() -> Spec {
    Spec::new(
        PURESCRIPT_KEYWORDS,
        &[(b'-', 4, SpecialAction::DoubleByteLineComment(b'-')), (b'{', 5, SpecialAction::NestedBlock2(b'-', b'-', b'}')), (b'"', 6, SpecialAction::Quoted(b'"')), (b'\'', 7, SpecialAction::CharOrLifetime)],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_python() -> Spec {
    Spec::new(
        PYTHON_KEYWORDS,
        &[(b'#', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::TripleOrQuoted(b'"')), (b'\'', 6, SpecialAction::TripleOrQuoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_q() -> Spec {
    Spec::new(
        Q_KEYWORDS,
        &[(b'/', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_qml() -> Spec {
    Spec::new(
        QML_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\'')), (b'`', 7, SpecialAction::Quoted(b'`'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_r() -> Spec {
    Spec::new(
        R_KEYWORDS,
        &[(b'.', 3, SpecialAction::None), (b'#', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_racket() -> Spec {
    Spec::new(
        RACKET_KEYWORDS,
        &[(b'-', 3, SpecialAction::None), (b'?', 3, SpecialAction::None), (b'!', 3, SpecialAction::None), (b';', 4, SpecialAction::LineComment), (b'#', 5, SpecialAction::Custom), (b'"', 6, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        Some(handle_racket_scheme_special),
        None,
        None,
    )
}
fn spec_raku() -> Spec {
    Spec::new(
        RAKU_KEYWORDS,
        &[(b'#', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        true,
        false,
        None,
        None,
        None,
    )
}
fn spec_rebol() -> Spec {
    Spec::new(
        REBOL_KEYWORDS,
        &[(b';', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_red() -> Spec {
    Spec::new(
        RED_KEYWORDS,
        &[(b';', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_rexx() -> Spec {
    Spec::new(
        REXX_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'-', 5, SpecialAction::DoubleByteLineComment(b'-')), (b'"', 6, SpecialAction::Quoted(b'"')), (b'\'', 7, SpecialAction::Quoted(b'\''))],
        true,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_ron() -> Spec {
    Spec::new(
        RON_KEYWORDS,
        &[(b'/', 4, SpecialAction::NestedCSlash), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::CharOrLifetime)],
        false,
        false,
        false,
        None,
        Some(handle_rust_ident),
        None,
    )
}
fn spec_ruby() -> Spec {
    Spec::new(
        RUBY_KEYWORDS,
        &[(b'#', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\'')), (b'`', 7, SpecialAction::Quoted(b'`'))],
        false,
        false,
        false,
        None,
        Some(handle_ruby_ident),
        Some(handle_ruby_line_start),
    )
}
fn spec_rust() -> Spec {
    Spec::new(
        RUST_KEYWORDS,
        &[(b'/', 4, SpecialAction::NestedCSlash), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::CharOrLifetime)],
        false,
        false,
        false,
        None,
        Some(handle_rust_ident),
        None,
    )
}
fn spec_sass() -> Spec {
    Spec::new(
        SASS_KEYWORDS,
        &[(b'-', 3, SpecialAction::None), (b'@', 3, SpecialAction::None), (b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        true,
        false,
        None,
        Some(handle_at_prefix_ident),
        None,
    )
}
fn spec_scala() -> Spec {
    Spec::new(
        SCALA_KEYWORDS,
        &[(b'$', 3, SpecialAction::None), (b's', 7, SpecialAction::Custom), (b'f', 7, SpecialAction::Custom), (b'r', 7, SpecialAction::Custom), (b'/', 4, SpecialAction::NestedCSlash), (b'"', 5, SpecialAction::TripleOrQuoted(b'"')), (b'\'', 6, SpecialAction::CharOrLifetime)],
        false,
        true,
        false,
        Some(handle_scala_special),
        None,
        None,
    )
}
fn spec_scheme() -> Spec {
    Spec::new(
        SCHEME_KEYWORDS,
        &[(b'-', 3, SpecialAction::None), (b'!', 3, SpecialAction::None), (b'?', 3, SpecialAction::None), (b'/', 3, SpecialAction::None), (b';', 4, SpecialAction::LineComment), (b'#', 5, SpecialAction::Custom), (b'"', 6, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        Some(handle_racket_scheme_special),
        None,
        None,
    )
}
fn spec_shen() -> Spec {
    Spec::new(
        SHEN_KEYWORDS,
        &[(b'\\', 4, SpecialAction::NestedBlock2(b'*', b'*', b'\\')), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_slang() -> Spec {
    Spec::new(
        SLANG_KEYWORDS,
        &[(b'/', 4, SpecialAction::SplicedCSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_smalltalk() -> Spec {
    Spec::new(
        SMALLTALK_KEYWORDS,
        &[(b'"', 4, SpecialAction::BlockUntilByte(b'"')), (b'\'', 5, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_smithy() -> Spec {
    Spec::new(
        SMITHY_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_sml() -> Spec {
    Spec::new(
        SML_KEYWORDS,
        &[(b'\'', 3, SpecialAction::None), (b'(', 4, SpecialAction::NestedBlock2(b'*', b'*', b')')), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_solidity() -> Spec {
    Spec::new(
        SOLIDITY_KEYWORDS,
        &[(b'$', 3, SpecialAction::None), (b'/', 4, SpecialAction::SplicedCSlash), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        true,
        false,
        None,
        None,
        None,
    )
}
fn spec_sparql() -> Spec {
    Spec::new(
        SPARQL_KEYWORDS,
        &[(b'#', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        true,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_spice() -> Spec {
    Spec::new(
        SPICE_KEYWORDS,
        &[(b'$', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"'))],
        true,
        false,
        false,
        None,
        None,
        Some(handle_star_line_start),
    )
}
fn spec_sql() -> Spec {
    Spec::new(
        SQL_KEYWORDS,
        &[(b'-', 4, SpecialAction::DoubleByteLineComment(b'-')), (b'/', 5, SpecialAction::CBlockOnly), (b'"', 6, SpecialAction::Quoted(b'"')), (b'\'', 7, SpecialAction::Custom), (b'`', 8, SpecialAction::Quoted(b'`')), (b'#', 9, SpecialAction::LineComment)],
        true,
        false,
        false,
        Some(handle_sql_special),
        None,
        None,
    )
}
fn spec_stan() -> Spec {
    Spec::new(
        STAN_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'#', 5, SpecialAction::LineCommentCur), (b'"', 6, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_starlark() -> Spec {
    Spec::new(
        STARLARK_KEYWORDS,
        &[(b'#', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::TripleOrQuoted(b'"')), (b'\'', 6, SpecialAction::TripleOrQuoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_stata() -> Spec {
    Spec::new(
        STATA_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        Some(handle_star_line_start),
    )
}
fn spec_supercollider() -> Spec {
    Spec::new(
        SUPERCOLLIDER_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_svelte() -> Spec {
    Spec::new(
        SVELTE_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'<', 5, SpecialAction::HtmlComment), (b'"', 6, SpecialAction::Quoted(b'"')), (b'\'', 7, SpecialAction::Quoted(b'\'')), (b'`', 8, SpecialAction::Quoted(b'`'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_swift() -> Spec {
    Spec::new(
        SWIFT_KEYWORDS,
        &[(b'/', 4, SpecialAction::NestedCSlash), (b'"', 5, SpecialAction::TripleOrQuoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_systemverilog() -> Spec {
    Spec::new(
        SYSTEMVERILOG_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        true,
        false,
        None,
        None,
        None,
    )
}
fn spec_tcl() -> Spec {
    Spec::new(
        TCL_KEYWORDS,
        &[(b':', 3, SpecialAction::None), (b'#', 4, SpecialAction::Custom), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        Some(handle_tcl_special),
        None,
        None,
    )
}
fn spec_tex() -> Spec {
    Spec::new(
        TEX_KEYWORDS,
        &[(b'_', 2, SpecialAction::None), (b'\\', 3, SpecialAction::None), (b'@', 3, SpecialAction::None), (b'%', 4, SpecialAction::Custom), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        Some(handle_tex_special),
        Some(handle_tex_ident),
        None,
    )
}
fn spec_thrift() -> Spec {
    Spec::new(
        THRIFT_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'#', 5, SpecialAction::LineComment), (b'"', 6, SpecialAction::Quoted(b'"')), (b'\'', 7, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_toml() -> Spec {
    Spec::new(
        TOML_KEYWORDS,
        &[(b'#', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_txl() -> Spec {
    Spec::new(
        TXL_KEYWORDS,
        &[(b'%', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_typescript() -> Spec {
    Spec::new(
        TYPESCRIPT_KEYWORDS,
        &[(b'$', 3, SpecialAction::None), (b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\'')), (b'`', 7, SpecialAction::None)],
        false,
        true,
        true,
        None,
        None,
        None,
    )
}
fn spec_uiua() -> Spec {
    Spec::new(
        UIUA_KEYWORDS,
        &[(b'#', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_v() -> Spec {
    Spec::new(
        V_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_vala() -> Spec {
    Spec::new(
        VALA_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::TripleOrQuoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\'')), (b'@', 7, SpecialAction::Custom)],
        false,
        false,
        false,
        Some(handle_vala_special),
        None,
        None,
    )
}
fn spec_vba() -> Spec {
    Spec::new(
        VBA_KEYWORDS,
        &[(b'\'', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"'))],
        true,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_verilog() -> Spec {
    Spec::new(
        VERILOG_KEYWORDS,
        &[(b'$', 3, SpecialAction::None), (b'/', 4, SpecialAction::SplicedCSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        true,
        false,
        None,
        None,
        None,
    )
}
fn spec_vhdl() -> Spec {
    Spec::new(
        VHDL_KEYWORDS,
        &[(b'-', 4, SpecialAction::DoubleByteLineComment(b'-')), (b'"', 5, SpecialAction::Quoted(b'"'))],
        true,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_vim() -> Spec {
    Spec::new(
        VIM_KEYWORDS,
        &[(b'"', 4, SpecialAction::LineComment), (b'#', 5, SpecialAction::LineComment), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_vue() -> Spec {
    Spec::new(
        VUE_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'<', 5, SpecialAction::HtmlComment), (b'"', 6, SpecialAction::Quoted(b'"')), (b'\'', 7, SpecialAction::Quoted(b'\'')), (b'`', 8, SpecialAction::Quoted(b'`'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_vyper() -> Spec {
    Spec::new(
        VYPER_KEYWORDS,
        &[(b'#', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::TripleOrQuoted(b'"')), (b'\'', 6, SpecialAction::TripleOrQuoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_wat() -> Spec {
    Spec::new(
        WAT_KEYWORDS,
        &[(b'-', 3, SpecialAction::None), (b'.', 3, SpecialAction::None), (b';', 4, SpecialAction::DoubleByteLineComment(b';')), (b'(', 5, SpecialAction::NestedBlock2(b';', b';', b')')), (b'"', 6, SpecialAction::Quoted(b'"'))],
        false,
        true,
        false,
        None,
        None,
        None,
    )
}
fn spec_wgsl() -> Spec {
    Spec::new(
        WGSL_KEYWORDS,
        &[(b'/', 4, SpecialAction::SplicedCSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_wit() -> Spec {
    Spec::new(
        WIT_KEYWORDS,
        &[(b'/', 4, SpecialAction::NestedCSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_wren() -> Spec {
    Spec::new(
        WREN_KEYWORDS,
        &[(b'/', 4, SpecialAction::NestedCSlash), (b'"', 5, SpecialAction::Quoted(b'"'))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_xml() -> Spec {
    Spec::new(
        XML_KEYWORDS,
        &[(b'-', 3, SpecialAction::None), (b':', 3, SpecialAction::None), (b'<', 4, SpecialAction::HtmlComment), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        true,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_xtend() -> Spec {
    Spec::new(
        XTEND_KEYWORDS,
        &[(b'/', 4, SpecialAction::CSlash), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        false,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_yaml() -> Spec {
    Spec::new(
        YAML_KEYWORDS,
        &[(b'#', 4, SpecialAction::LineComment), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\''))],
        true,
        false,
        false,
        None,
        None,
        None,
    )
}
fn spec_zig() -> Spec {
    Spec::new(
        ZIG_KEYWORDS,
        &[(b'/', 4, SpecialAction::DoubleByteLineComment(b'/')), (b'"', 5, SpecialAction::Quoted(b'"')), (b'\'', 6, SpecialAction::Quoted(b'\'')), (b'\\', 7, SpecialAction::Custom)],
        false,
        false,
        false,
        Some(handle_zig_special),
        None,
        None,
    )
}

pub fn build_all_specs() -> Box<[Spec; LANG_COUNT]> {
    Box::new([
        spec_c(),
        spec_cpp(),
        spec_rust(),
        spec_python(),
        spec_perl(),
        spec_go(),
        spec_zig(),
        spec_odin(),
        spec_javascript(),
        spec_typescript(),
        spec_lua(),
        spec_java(),
        spec_csharp(),
        spec_ruby(),
        spec_php(),
        spec_swift(),
        spec_kotlin(),
        spec_bash(),
        spec_sql(),
        spec_dart(),
        spec_scala(),
        spec_haskell(),
        spec_ocaml(),
        spec_gleam(),
        spec_d(),
        spec_nim(),
        spec_fortran(),
        spec_elixir(),
        spec_erlang(),
        spec_julia(),
        spec_r(),
        spec_matlab(),
        spec_solidity(),
        spec_fsharp(),
        spec_mojo(),
        spec_verilog(),
        spec_cuda(),
        spec_wgsl(),
        spec_ada(),
        spec_groovy(),
        spec_clojure(),
        spec_assembly(),
        spec_tcl(),
        spec_scheme(),
        spec_json(),
        spec_toml(),
        spec_yaml(),
        spec_dockerfile(),
        spec_makefile(),
        spec_cmake(),
        spec_glsl(),
        spec_hlsl(),
        spec_objc(),
        spec_v(),
        spec_clisp(),
        spec_pascal(),
        spec_powershell(),
        spec_fish(),
        spec_awk(),
        spec_hare(),
        spec_html(),
        spec_xml(),
        spec_css(),
        spec_graphql(),
        spec_protobuf(),
        spec_cobol(),
        spec_vhdl(),
        spec_c(),
        spec_cpp(),
        spec_sass(),
        spec_nix(),
        spec_hcl(),
        spec_llvm(),
        spec_wat(),
        spec_tex(),
        spec_elm(),
        spec_purescript(),
        spec_racket(),
        spec_sml(),
        spec_systemverilog(),
        spec_meson(),
        spec_starlark(),
        spec_just(),
        spec_svelte(),
        spec_vue(),
        spec_astro(),
        spec_objcpp(),
        spec_actionscript(),
        spec_apex(),
        spec_autohotkey(),
        spec_crystal(),
        spec_vala(),
        spec_chapel(),
        spec_pony(),
        spec_ballerina(),
        spec_coffeescript(),
        spec_less(),
        spec_vim(),
        spec_batch(),
        spec_haxe(),
        spec_qml(),
        spec_ron(),
        spec_thrift(),
        spec_prisma(),
        spec_kdl(),
        spec_capnp(),
        spec_cue(),
        spec_jsonnet(),
        spec_dhall(),
        spec_nickel(),
        spec_bicep(),
        spec_wit(),
        spec_move_lang(),
        spec_cairo(),
        spec_vyper(),
        spec_fennel(),
        spec_hy(),
        spec_elisp(),
        spec_raku(),
        spec_forth(),
        spec_smalltalk(),
        spec_wren(),
        spec_flatbuffers(),
        spec_smithy(),
        spec_janet(),
        spec_idris(),
        spec_modelica(),
        spec_stan(),
        spec_shen(),
        spec_firrtl(),
        spec_abap(),
        spec_stata(),
        spec_gdscript(),
        spec_prolog(),
        spec_agda(),
        spec_opencl(),
        spec_postscript(),
        spec_grain(),
        spec_prql(),
        spec_q(),
        spec_slang(),
        spec_autoit(),
        spec_lean(),
        spec_uiua(),
        spec_bqn(),
        spec_cypher(),
        spec_gherkin(),
        spec_eiffel(),
        spec_supercollider(),
        spec_red(),
        spec_koka(),
        spec_bluespec(),
        spec_modula2(),
        spec_rexx(),
        spec_rebol(),
        spec_factor(),
        spec_logtalk(),
        spec_sparql(),
        spec_chuck(),
        spec_io(),
        spec_pike(),
        spec_dylan(),
        spec_openscad(),
        spec_p4(),
        spec_alloy(),
        spec_applescript(),
        spec_carp(),
        spec_livescript(),
        spec_moonscript(),
        spec_modula3(),
        spec_oberon(),
        spec_clean(),
        spec_holyc(),
        spec_clarity(),
        spec_pawn(),
        spec_blitzmax(),
        spec_asymptote(),
        spec_gnuplot(),
        spec_processing(),
        spec_mlir(),
        spec_txl(),
        spec_pact(),
        spec_arduino(),
        spec_vba(),
        spec_ceylon(),
        spec_fantom(),
        spec_xtend(),
        spec_abnf(),
        spec_al(),
        spec_j_lang(),
        spec_spice(),
        spec_ats(),
    ])
}

pub const ALL_KEYWORD_NAMES: [&[&str]; LANG_COUNT] = [
    C_KEYWORDS,
    CPP_KEYWORDS,
    RUST_KEYWORDS,
    PYTHON_KEYWORDS,
    PERL_KEYWORDS,
    GO_KEYWORDS,
    ZIG_KEYWORDS,
    ODIN_KEYWORDS,
    JAVASCRIPT_KEYWORDS,
    TYPESCRIPT_KEYWORDS,
    LUA_KEYWORDS,
    JAVA_KEYWORDS,
    CSHARP_KEYWORDS,
    RUBY_KEYWORDS,
    PHP_KEYWORDS,
    SWIFT_KEYWORDS,
    KOTLIN_KEYWORDS,
    BASH_KEYWORDS,
    SQL_KEYWORDS,
    DART_KEYWORDS,
    SCALA_KEYWORDS,
    HASKELL_KEYWORDS,
    OCAML_KEYWORDS,
    GLEAM_KEYWORDS,
    D_KEYWORDS,
    NIM_KEYWORDS,
    FORTRAN_KEYWORDS,
    ELIXIR_KEYWORDS,
    ERLANG_KEYWORDS,
    JULIA_KEYWORDS,
    R_KEYWORDS,
    MATLAB_KEYWORDS,
    SOLIDITY_KEYWORDS,
    FSHARP_KEYWORDS,
    MOJO_KEYWORDS,
    VERILOG_KEYWORDS,
    CUDA_KEYWORDS,
    WGSL_KEYWORDS,
    ADA_KEYWORDS,
    GROOVY_KEYWORDS,
    CLOJURE_KEYWORDS,
    ASSEMBLY_KEYWORDS,
    TCL_KEYWORDS,
    SCHEME_KEYWORDS,
    JSON_KEYWORDS,
    TOML_KEYWORDS,
    YAML_KEYWORDS,
    DOCKERFILE_KEYWORDS,
    MAKEFILE_KEYWORDS,
    CMAKE_KEYWORDS,
    GLSL_KEYWORDS,
    HLSL_KEYWORDS,
    OBJC_KEYWORDS,
    V_KEYWORDS,
    CLISP_KEYWORDS,
    PASCAL_KEYWORDS,
    POWERSHELL_KEYWORDS,
    FISH_KEYWORDS,
    AWK_KEYWORDS,
    HARE_KEYWORDS,
    HTML_KEYWORDS,
    XML_KEYWORDS,
    CSS_KEYWORDS,
    GRAPHQL_KEYWORDS,
    PROTOBUF_KEYWORDS,
    COBOL_KEYWORDS,
    VHDL_KEYWORDS,
    C_KEYWORDS,
    CPP_KEYWORDS,
    SASS_KEYWORDS,
    NIX_KEYWORDS,
    HCL_KEYWORDS,
    LLVM_KEYWORDS,
    WAT_KEYWORDS,
    TEX_KEYWORDS,
    ELM_KEYWORDS,
    PURESCRIPT_KEYWORDS,
    RACKET_KEYWORDS,
    SML_KEYWORDS,
    SYSTEMVERILOG_KEYWORDS,
    MESON_KEYWORDS,
    STARLARK_KEYWORDS,
    JUST_KEYWORDS,
    SVELTE_KEYWORDS,
    VUE_KEYWORDS,
    ASTRO_KEYWORDS,
    OBJCPP_KEYWORDS,
    ACTIONSCRIPT_KEYWORDS,
    APEX_KEYWORDS,
    AUTOHOTKEY_KEYWORDS,
    CRYSTAL_KEYWORDS,
    VALA_KEYWORDS,
    CHAPEL_KEYWORDS,
    PONY_KEYWORDS,
    BALLERINA_KEYWORDS,
    COFFEESCRIPT_KEYWORDS,
    LESS_KEYWORDS,
    VIM_KEYWORDS,
    BATCH_KEYWORDS,
    HAXE_KEYWORDS,
    QML_KEYWORDS,
    RON_KEYWORDS,
    THRIFT_KEYWORDS,
    PRISMA_KEYWORDS,
    KDL_KEYWORDS,
    CAPNP_KEYWORDS,
    CUE_KEYWORDS,
    JSONNET_KEYWORDS,
    DHALL_KEYWORDS,
    NICKEL_KEYWORDS,
    BICEP_KEYWORDS,
    WIT_KEYWORDS,
    MOVE_LANG_KEYWORDS,
    CAIRO_KEYWORDS,
    VYPER_KEYWORDS,
    FENNEL_KEYWORDS,
    HY_KEYWORDS,
    ELISP_KEYWORDS,
    RAKU_KEYWORDS,
    FORTH_KEYWORDS,
    SMALLTALK_KEYWORDS,
    WREN_KEYWORDS,
    FLATBUFFERS_KEYWORDS,
    SMITHY_KEYWORDS,
    JANET_KEYWORDS,
    IDRIS_KEYWORDS,
    MODELICA_KEYWORDS,
    STAN_KEYWORDS,
    SHEN_KEYWORDS,
    FIRRTL_KEYWORDS,
    ABAP_KEYWORDS,
    STATA_KEYWORDS,
    GDSCRIPT_KEYWORDS,
    PROLOG_KEYWORDS,
    AGDA_KEYWORDS,
    OPENCL_KEYWORDS,
    POSTSCRIPT_KEYWORDS,
    GRAIN_KEYWORDS,
    PRQL_KEYWORDS,
    Q_KEYWORDS,
    SLANG_KEYWORDS,
    AUTOIT_KEYWORDS,
    LEAN_KEYWORDS,
    UIUA_KEYWORDS,
    BQN_KEYWORDS,
    CYPHER_KEYWORDS,
    GHERKIN_KEYWORDS,
    EIFFEL_KEYWORDS,
    SUPERCOLLIDER_KEYWORDS,
    RED_KEYWORDS,
    KOKA_KEYWORDS,
    BLUESPEC_KEYWORDS,
    MODULA2_KEYWORDS,
    REXX_KEYWORDS,
    REBOL_KEYWORDS,
    FACTOR_KEYWORDS,
    LOGTALK_KEYWORDS,
    SPARQL_KEYWORDS,
    CHUCK_KEYWORDS,
    IO_KEYWORDS,
    PIKE_KEYWORDS,
    DYLAN_KEYWORDS,
    OPENSCAD_KEYWORDS,
    P4_KEYWORDS,
    ALLOY_KEYWORDS,
    APPLESCRIPT_KEYWORDS,
    CARP_KEYWORDS,
    LIVESCRIPT_KEYWORDS,
    MOONSCRIPT_KEYWORDS,
    MODULA3_KEYWORDS,
    OBERON_KEYWORDS,
    CLEAN_KEYWORDS,
    HOLYC_KEYWORDS,
    CLARITY_KEYWORDS,
    PAWN_KEYWORDS,
    BLITZMAX_KEYWORDS,
    ASYMPTOTE_KEYWORDS,
    GNUPLOT_KEYWORDS,
    PROCESSING_KEYWORDS,
    MLIR_KEYWORDS,
    TXL_KEYWORDS,
    PACT_KEYWORDS,
    ARDUINO_KEYWORDS,
    VBA_KEYWORDS,
    CEYLON_KEYWORDS,
    FANTOM_KEYWORDS,
    XTEND_KEYWORDS,
    ABNF_KEYWORDS,
    AL_KEYWORDS,
    J_LANG_KEYWORDS,
    SPICE_KEYWORDS,
    ATS_KEYWORDS,
];
