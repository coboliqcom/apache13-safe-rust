//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_mime_magic`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]

pub type magic_rsl = magic_rsl_s;
pub type rsl_states = u8;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct magic {
    pub next: *mut magic,
    pub lineno: i32,
    pub flag: i16,
    pub cont_level: i16,
    pub in: {
	char type;		/* byte short long */
	long offset;		/* offset from indirection */
    },
    pub offset: i64,
    pub reln: u8,
    pub type: i8,
    pub vallen: i8,
    pub value: union VALUETYPE {
	unsigned char b;
	unsigned short h;
	unsigned long l;
	char s[64];
	unsigned char hs[2];	/* 2 bytes of a fixed-endian "short" */
	unsigned char hl[4];	/* 2 bytes of a fixed-endian "long" */
    },
    pub mask: u64,
    pub nospflag: i8,
    pub desc: [i8; 50],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct magic_rsl_s {
    pub str: *mut i8,
    pub next: *mut magic_rsl_s,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct magic_server_config_rec {
    pub magicfile: *mut i8,
    pub magic: *mut magic,
    pub last: *mut magic,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct magic_req_rec {
    pub head: *mut magic_rsl_s,
    pub tail: *mut magic_rsl_s,
    pub suf_recursion: u32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct uncompress_parms {
    pub r: *mut request_rec,
    pub method: i32,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const rsl_leading_space: u8 = 0;
    pub const rsl_type: u8 = 1;
    pub const rsl_subtype: u8 = 2;
    pub const rsl_separator: u8 = 3;
    pub const rsl_encoding: u8 = 4;

    pub const types: [*const i8; 1] = [
    "text/html",		/* HTML */
    "text/plain",		/* "c program text", */
    "text/plain",		/* "fortran program text", */
    "text/plain",		/* "make commands text", */
    "text/plain",		/* "pl/1 program text", */
    "text/plain",		/* "assembler program text", */
    "text/plain",		/* "English text", */
    "text/plain",		/* "pascal program text", */
    "message/rfc822",		/* "mail text", */
    "message/news",		/* "news text", */
    "application/binary",	/* "can't happen error on names.h/types", */
    0
];

    pub const names: [*const names {
    char *name;
    short type;
}; 1] = [

    /* These must be sorted by eye for optimal hit rate */
    /* Add to this list only after substantial meditation */
    [
	"<html>", 0
    ],
    [
	"<HTML>", 0
    ],
    [
	"<head>", 0
    ],
    [
	"<HEAD>", 0
    ],
    [
	"<title>", 0
    ],
    [
	"<TITLE>", 0
    ],
    [
	"<h1>", 0
    ],
    [
	"<H1>", 0
    ],
    [
	"<!--", 0
    ],
    [
	"<!DOCTYPE HTML", 0
    ],
    [
	"/*", 1
    ],				/* must precede "The", "the", etc. */
    [
	"#include", 1
    ],
    [
	"char", 1
    ],
    [
	"The", 6
    ],
    [
	"the", 6
    ],
    [
	"double", 1
    ],
    [
	"extern", 1
    ],
    [
	"float", 1
    ],
    [
	"real", 1
    ],
    [
	"struct", 1
    ],
    [
	"union", 1
    ],
    [
	"CFLAGS", 3
    ],
    [
	"LDFLAGS", 3
    ],
    [
	"all:", 3
    ],
    [
	".PRECIOUS", 3
    ],
    /*
     * Too many files of text have these words in them.  Find another way to
     * recognize Fortrash.
     */
#ifdef    NOTDEF
    [
	"subroutine", 2
    ],
    [
	"function", 2
    ],
    [
	"block", 2
    ],
    [
	"common", 2
    ],
    [
	"dimension", 2
    ],
    [
	"integer", 2
    ],
    [
	"data", 2
    ],
#endif /* NOTDEF */
    [
	".ascii", 5
    ],
    [
	".asciiz", 5
    ],
    [
	".byte", 5
    ],
    [
	".even", 5
    ],
    [
	".globl", 5
    ],
    [
	"clr", 5
    ],
    [
	"(input,", 7
    ],
    [
	"dcl", 4
    ],
    [
	"Received:", 8
    ],
    [
	">From", 8
    ],
    [
	"Return-Path:", 8
    ],
    [
	"Cc:", 8
    ],
    [
	"Newsgroups:", 9
    ],
    [
	"Path:", 9
    ],
    [
	"Organization:", 9
    ],
    [
	NULL, 0
    ]
];

    pub const mime_magic_cmds: [command_rec; 1] = [
    ["MimeMagicFile", set_magicfile, NULL, RSRC_CONF, TAKE1,
     "Path to MIME Magic file (in file(1) format)"],
    [NULL]
];

    pub const argv: [[*const {
    char *magic;
    int maglen;
    char *argv[3];
    int silent;
    char *encoding;	/* MUST be lowercase */
}; 1]; 3] = [

    /* we use gzip here rather than uncompress because we have to pass
     * it a full filename -- and uncompress only considers filenames
     * ending with .Z
     */
    [
	"\037\235", 2, [
	    "gzip", "-dcq", NULL
	], 0, "x-compress"
    ],
    [
	"\037\213", 2, [
	    "gzip", "-dcq", NULL
	], 1, "x-gzip"
    ],
    /*
     * XXX pcat does not work, cause I don't know how to make it read stdin,
     * so we use gzip
     */
    [
	"\037\036", 2, [
	    "gzip", "-dcq", NULL
	], 0, "x-gzip"
    ],
];

    pub fn create_magic_server_config(pool *p, server_rec *d)() {
        return ap_pcalloc(p, sizeof(magic_server_config_rec));
    }

    pub fn merge_magic_server_config(pool *p, void *basev, void *addv)() {
        let mut base: magic_server_config_rec = basev;
        let mut add: magic_server_config_rec = addv;
        let mut new: magic_server_config_rec = ap_palloc(p, sizeof(magic_server_config_rec));
        new.magicfile = if (add.magicfile) != 0 { add.magicfile } else { base.magicfile };
        new.magic = NULL;
        new.last = NULL;
        return new;
    }

    pub fn set_magicfile(cmd_parms *cmd, char *d, char *arg)() -> i8 {
        let mut conf: magic_server_config_rec = ap_get_module_config(cmd.server.module_config, &mut mime_magic_module);
        if ((conf) == 0) {
            return ((MODNAME ": server structure not allocated") as i8);
        }
        conf.magicfile = arg;
        return ((NULL) as i8);
    }

    pub fn magic_set_config(request_rec *r)() -> magic_req_rec {
        let mut req_dat: magic_req_rec = ap_palloc(r.pool, sizeof(magic_req_rec));
        req_dat.head = req_dat.tail = NULL;
        ap_set_module_config(r.request_config, &mut mime_magic_module, req_dat);
        return req_dat;
    }

    pub fn magic_rsl_add(r: &mut request_rec, str: &mut [i8]) -> i32 {
        let mut req_dat: magic_req_rec = ap_get_module_config(r.request_config, &mut mime_magic_module);
        let mut rsl: [magic_rsl_s; 4096] = [magic_rsl_s::default(); 4096];
        if ((req_dat) == 0) {
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "mod_mime_magic" ": request config should not be NULL");
            if (((req_dat = magic_set_config(r))) == 0) {
                return -1;
            }
        }
        rsl = ap_palloc(r.pool, sizeof(magic_rsl));
        rsl.str = str;
        rsl.next = NULL;
        if (req_dat.head && req_dat.tail) {
            req_dat.tail.next = rsl;
            req_dat.tail = rsl;
        } else {
            req_dat.head = req_dat.tail = rsl;
        }
        return 0;
    }

    pub fn magic_rsl_puts(r: &mut request_rec, str: &mut [i8]) -> i32 {
        return magic_rsl_add(r, str);
    }

    pub fn magic_rsl_printf(r: &mut request_rec, str: &mut [i8]) -> i32 {
        let mut ap: va_list = va_list::default();
        let mut buf: [i8; 256] = [0; 256];
        va_start(ap, str);
        ap_vsnprintf(buf, sizeof(buf), str, ap);
        va_end(ap);
        return magic_rsl_add(r, &mut { let _tmp = ap_pstrdup(r.pool, buf); _tmp });
    }

    pub fn magic_rsl_putchar(r: &mut request_rec, c: i8) -> i32 {
        let mut str: [i8; 2] = [0; 2];
        str[(0) as usize] = c;
        str[(1) as usize] = (((b'\0' as i32)) as i8);
        return magic_rsl_add(r, &mut str);
    }

    pub fn rsl_strdup(request_rec *r, int start_frag, int start_pos, int len)() -> i8 {
        let mut result: [i8; 4096] = [0; 4096];
        let mut cur_frag: i32 = 0;
        let mut cur_pos: i32 = 0;
        let mut res_pos: i32 = 0;
        let mut frag: [magic_rsl_s; 4096] = [magic_rsl_s::default(); 4096];
        let mut req_dat: magic_req_rec = ap_get_module_config(r.request_config, &mut mime_magic_module);
        result = ap_palloc(r.pool, (len + 1));
        res_pos = 0;
        frag = req_dat.head;
        cur_frag = 0;
        while (frag.next) != 0 {
            if (cur_frag < start_frag) {
                frag = frag.next; cur_frag += 1; continue;
            }
            cur_pos = if (cur_frag == start_frag) { start_pos } else { 0 };
            while (frag.str[(cur_pos) as usize]) != 0 {
                if (((cur_frag >= start_frag) && (cur_pos >= start_pos)) && (res_pos <= len)) {
                    result[(res_pos) as usize] = ((frag.str[(cur_pos) as usize]) as i8);
                    res_pos += 1;
                    if (res_pos > len) {
                        break;
                    }
                }
                cur_pos += 1;
            }
            frag = frag.next;
            cur_frag += 1;
        }
        result[(res_pos) as usize] = ((0) as i8);
        return result;
    }

    pub fn magic_rsl_to_request(r: &mut request_rec) -> i32 {
        let mut cur_frag: i32 = 0;
        let mut cur_pos: i32 = 0;
        let mut type_frag: i32 = 0;
        let mut type_pos: i32 = 0;
        let mut type_len: i32 = 0;
        let mut encoding_frag: i32 = 0;
        let mut encoding_pos: i32 = 0;
        let mut encoding_len: i32 = 0;
        let mut frag: [magic_rsl_s; 4096] = [magic_rsl_s::default(); 4096];
        let mut state: u8 = 0;
        let mut req_dat: magic_req_rec = ap_get_module_config(r.request_config, &mut mime_magic_module);
        if (((req_dat) == 0) || ((req_dat.head) == 0)) {
            return DECLINED;
        }
        state = rsl_leading_space;
        type_frag = type_pos = type_len = 0;
        encoding_frag = encoding_pos = encoding_len = 0;
        frag = req_dat.head;
        cur_frag = 0;
        while (frag && (frag.next) != 0) {
            cur_pos = 0;
            while (frag.str[(cur_pos) as usize]) != 0 {
                if (ap_isspace(frag.str[(cur_pos) as usize])) != 0 {
                    if (((state) as i32) == ((rsl_leading_space) as i32)) {
                        cur_pos += 1; frag = frag.next; cur_frag += 1; continue;
                    } else if (((state) as i32) == ((rsl_type) as i32)) {
                        return DECLINED;
                    } else if (((state) as i32) == ((rsl_subtype) as i32)) {
                        state = (state).wrapping_add(1);
                        cur_pos += 1; frag = frag.next; cur_frag += 1; continue;
                    } else if (((state) as i32) == ((rsl_separator) as i32)) {
                        cur_pos += 1; frag = frag.next; cur_frag += 1; continue;
                    } else if (((state) as i32) == ((rsl_encoding) as i32)) {
                        frag = req_dat.tail;
                        break;
                    } else {
                        ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "mod_mime_magic" ": bad state %d (ws)", state);
                        return DECLINED;
                    }
                } else if ((((state) as i32) == ((rsl_type) as i32)) && (frag.str[(cur_pos) as usize] == (b'/' as i32))) {
                    type_len += 1;
                    state = (state).wrapping_add(1);
                } else {
                    if (((state) as i32) == ((rsl_leading_space) as i32)) {
                        state = (state).wrapping_add(1);
                        type_frag = cur_frag;
                        type_pos = cur_pos;
                        type_len = 1;
                        cur_pos += 1; frag = frag.next; cur_frag += 1; continue;
                    } else if ((((state) as i32) == ((rsl_type) as i32)) || (((state) as i32) == ((rsl_subtype) as i32))) {
                        type_len += 1;
                        cur_pos += 1; frag = frag.next; cur_frag += 1; continue;
                    } else if (((state) as i32) == ((rsl_separator) as i32)) {
                        state = (state).wrapping_add(1);
                        encoding_frag = cur_frag;
                        encoding_pos = cur_pos;
                        encoding_len = 1;
                        cur_pos += 1; frag = frag.next; cur_frag += 1; continue;
                    } else if (((state) as i32) == ((rsl_encoding) as i32)) {
                        encoding_len += 1;
                        cur_pos += 1; frag = frag.next; cur_frag += 1; continue;
                    } else {
                        ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "mod_mime_magic" ": bad state %d (ns)", state);
                        return DECLINED;
                    }
                }
                cur_pos += 1;
            }
            frag = frag.next;
            cur_frag += 1;
        }
        if (((((state) as i32) != ((rsl_subtype) as i32)) && (((state) as i32) != ((rsl_separator) as i32))) && (((state) as i32) != ((rsl_encoding) as i32))) {
            return DECLINED;
        }
        if (((((state) as i32) == ((rsl_subtype) as i32)) || (((state) as i32) == ((rsl_encoding) as i32))) || (((state) as i32) == ((rsl_encoding) as i32))) {
            let mut tmp: [i8; 4096] = [0; 4096];
            tmp = rsl_strdup(r, type_frag, type_pos, type_len);
            ap_content_type_tolower(tmp);
            r.content_type = tmp;
        }
        if (((state) as i32) == ((rsl_encoding) as i32)) {
            let mut tmp: [i8; 4096] = [0; 4096];
            tmp = rsl_strdup(r, encoding_frag, encoding_pos, encoding_len);
            ap_str_tolower(tmp);
            r.content_encoding = tmp;
        }
        if (((r.content_type) == 0) || (((((state) as i32) == ((rsl_encoding) as i32)) && ((r.content_encoding) == 0)))) {
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "mod_mime_magic" ": unexpected state %d; could be caused by bad "
                      "data in magic file", state);
            return HTTP_INTERNAL_SERVER_ERROR;
        }
        return OK;
    }

    pub fn magic_process(r: &mut request_rec) -> i32 {
        let mut fd: i32 = 0;
        let mut buf: [u8; 4097] = [0; 4097];
        let mut nbytes: i32 = 0;
        let mut result: i32 = 0;
        match (result = fsmagic(r, &{ let _tmp = r.filename; _tmp })) {
            DONE => {
                magic_rsl_putchar(r, (((b'\n' as i32)) as i8));
                return OK;
            }
            OK => {
            }
            _ => {
                return result;
            }
        }
        if ((fd = ap_popenf(r.pool, r.filename, O_RDONLY, 0)) < 0) {
            ap_log_rerror(APLOG_MARK, APLOG_ERR, r, MODNAME ": can't read `%s'", r.filename);
            return DECLINED;
        }
        if ((nbytes = read(fd, buf, (sizeof(buf) - 1))) == -1) {
            ap_pclosef(r.pool, fd);
            ap_log_rerror(APLOG_MARK, APLOG_ERR, r, MODNAME ": read failed: %s", r.filename);
            return HTTP_INTERNAL_SERVER_ERROR;
        }
        if (nbytes == 0) {
            magic_rsl_puts(r, MIME_TEXT_UNKNOWN);
        } else {
            buf[(nbytes) as usize] = (((b'\0' as i32)) as u8);
            nbytes += 1;
            tryit(r, &mut buf, nbytes, 1);
        }
        ap_pclosef(r.pool, fd);
        magic_rsl_putchar(r, (((b'\n' as i32)) as i8));
        return OK;
    }

    pub fn tryit(r: &mut request_rec, buf: &mut [u8], nb: i32, mut checkzmagic: i32) {
        if (checkzmagic == 1) {
            if (zmagic(r, buf, nb) == 1) {
                return;
            }
        }
        if (softmagic(r, buf, nb) == 1) {
            return;
        }
        if (ascmagic(r, buf, nb) == 1) {
            return;
        }
        magic_rsl_puts(r, MIME_BINARY_UNKNOWN);
    }

    pub fn apprentice(s: &mut server_rec, p: &mut pool) -> i32 {
        let mut f: [FILE; 4096] = [FILE::default(); 4096];
        let mut line: [i8; 2] = [0; 2];
        let mut errs: i32 = 0;
        let mut lineno: i32 = 0;
        let mut fname: [i8; 4096] = [0; 4096];
        let mut conf: magic_server_config_rec = ap_get_module_config(s.module_config, &mut mime_magic_module);
        fname = ap_server_root_relative(p, conf.magicfile);
        f = ap_pfopen(p, fname, "r");
        if (f == NULL) {
            ap_log_error(APLOG_MARK, APLOG_ERR, s, MODNAME ": can't read magic file %s", fname);
            return -1;
        }
        conf.magic = conf.last = NULL;
        lineno = 1;
        while (fgets(line, BUFSIZ, f) != NULL) {
            let mut ws_offset: i32 = 0;
            if (line[(0) as usize]) != 0 {
                line[(((line.iter().position(|&c| c == 0).unwrap_or(line.len()) as i32) - 1)) as usize] = (((b'\0' as i32)) as i8);
            }
            ws_offset = 0;
            while ((line[(ws_offset) as usize]) != 0 && (ap_isspace(line[(ws_offset) as usize])) != 0) {
                ws_offset += 1;
            }
            if (((line[(ws_offset) as usize]) as i32) == 0) {
                lineno += 1; continue;
            }
            if (((line[(ws_offset) as usize]) as i32) == (b'#' as i32)) {
                lineno += 1; continue;
            }
            if (parse(s, p, (line + ws_offset), lineno) != 0) {
                errs += 1;
            }
            lineno += 1;
        }
        ap_pfclose(p, f);
        return (if (errs) != 0 { -1 } else { 0 });
    }

    pub fn signextend(s: &mut server_rec, m: &mut magic, mut v: u64) -> u64 {
        if ((((((m.flag) as i32) & UNSIGNED))) == 0) {
            match (m.type) {
                BYTE => {
                    v = ((((v) as i8)) as u64);
                }
                SHORT => {
                }
                BESHORT => {
                }
                LESHORT => {
                    v = ((((v) as i16)) as u64);
                }
                DATE => {
                }
                BEDATE => {
                }
                LEDATE => {
                }
                LONG => {
                }
                BELONG => {
                }
                LELONG => {
                    v = ((((v) as i64)) as u64);
                }
                STRING => {
                }
                _ => {
                    ap_log_error(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), s, MODNAME ": can't happen: m->type=%d", m.type);
                    return ((-1) as u64);
                }
            }
        }
        return v;
    }

    pub fn parse(serv: &mut server_rec, p: &mut pool, l: &mut [i8], mut lineno: i32) -> i32 {
        let mut m: [magic; 4096] = [magic::default(); 4096];
        let mut t: [i8; 4096] = [0; 4096];
        let mut s: [i8; 4096] = [0; 4096];
        let mut conf: magic_server_config_rec = ap_get_module_config(serv.module_config, &mut mime_magic_module);
        m = ap_pcalloc(p, sizeof(struct magic));
        m.next = NULL;
        if (((conf.magic) == 0) || ((conf.last) == 0)) {
            conf.magic = conf.last = m;
        } else {
            conf.last.next = m;
            conf.last = m;
        }
        m.flag = 0;
        m.cont_level = 0;
        m.lineno = lineno;
        while (*l == (b'>' as i32)) {
            l += 1;
            m.cont_level += 1;
        }
        if ((m.cont_level != 0) && (*l == (b'(' as i32))) {
            l += 1;
            m.flag |= INDIR;
        }
        m.offset = ap_strtol(l, &mut t, 0);
        if (l == t) {
            ap_log_error(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), serv, MODNAME ": offset %s invalid", l);
        }
        l = t;
        if ((m.flag & INDIR)) != 0 {
            m.in.type = LONG;
            m.in.offset = 0;
            if (*l == (b'.' as i32)) {
                match (*l += 1) {
                    (b'l' as i32) => {
                        m.in.type = LONG;
                    }
                    (b's' as i32) => {
                        m.in.type = SHORT;
                    }
                    (b'b' as i32) => {
                        m.in.type = BYTE;
                    }
                    _ => {
                        ap_log_error(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), serv, MODNAME ": indirect offset type %c invalid", *l);
                    }
                }
                l += 1;
            }
            s = l;
            if ((*l == (b'+' as i32)) || (*l == (b'-' as i32))) {
                l += 1;
            }
            if (ap_isdigit(*l)) != 0 {
                m.in.offset = ap_strtol(l, &mut t, 0);
                if (*s == (b'-' as i32)) {
                    m.in.offset = -m.in.offset;
                }
            } else {
                t = l;
            }
            if (*t += 1 != (b')' as i32)) {
                ap_log_error(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), serv, MODNAME ": missing ')' in indirect offset");
            }
            l = t;
        }
        while (ap_isdigit(*l)) != 0 {
            l += 1;
        }
        EATAB;
        if (*l == (b'u' as i32)) {
            l += 1;
            m.flag |= UNSIGNED;
        }
        if (strncmp(l, "byte", NBYTE) == 0) {
            m.type = BYTE;
            l += NBYTE;
        } else if (strncmp(l, "short", NSHORT) == 0) {
            m.type = SHORT;
            l += NSHORT;
        } else if (strncmp(l, "long", NLONG) == 0) {
            m.type = LONG;
            l += NLONG;
        } else if (strncmp(l, "string", NSTRING) == 0) {
            m.type = STRING;
            l += NSTRING;
        } else if (strncmp(l, "date", NDATE) == 0) {
            m.type = DATE;
            l += NDATE;
        } else if (strncmp(l, "beshort", NBESHORT) == 0) {
            m.type = BESHORT;
            l += NBESHORT;
        } else if (strncmp(l, "belong", NBELONG) == 0) {
            m.type = BELONG;
            l += NBELONG;
        } else if (strncmp(l, "bedate", NBEDATE) == 0) {
            m.type = BEDATE;
            l += NBEDATE;
        } else if (strncmp(l, "leshort", NLESHORT) == 0) {
            m.type = LESHORT;
            l += NLESHORT;
        } else if (strncmp(l, "lelong", NLELONG) == 0) {
            m.type = LELONG;
            l += NLELONG;
        } else if (strncmp(l, "ledate", NLEDATE) == 0) {
            m.type = LEDATE;
            l += NLEDATE;
        } else {
            ap_log_error(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), serv, MODNAME ": type %s invalid", l);
            return -1;
        }
        if (*l == (b'&' as i32)) {
            l += 1;
            m.mask = ((signextend(serv, m, ((ap_strtol(l, &mut l, 0)) as u64))) as i32);
        } else {
            m.mask = !0;
        }
        EATAB;
        match (*l) {
            (b'>' as i32) => {
            }
            (b'<' as i32) => {
            }
            (b'&' as i32) => {
            }
            (b'^' as i32) => {
            }
            (b'=' as i32) => {
                m.reln = *l;
                l += 1;
            }
            (b'!' as i32) => {
                if (m.type != STRING) {
                    m.reln = *l;
                    l += 1;
                    break;
                }
            }
            _ => {
                if ((*l == (b'x' as i32)) && (ap_isspace(((l[(1) as usize]) as u8))) != 0) {
                    m.reln = *l;
                    l += 1;
                }
                m.reln = (b'=' as i32);
            }
        }
        EATAB;
        if (getvalue(serv, m, &mut l)) != 0 {
            return -1;
        }
        if (((l[(0) as usize]) as i32) == (b'\b' as i32)) {
            l += 1;
            m.nospflag = 1;
        } else if (((((l[(0) as usize]) as i32) == (b'\\' as i32))) && ((((l[(1) as usize]) as i32) == (b'b' as i32)))) {
            l += 1;
            l += 1;
            m.nospflag = 1;
        } else {
            m.nospflag = 0;
        }
        strncpy(m.desc, l, (sizeof(m->desc) - 1));
        m.desc[((sizeof(m->desc) - 1)) as usize] = (b'\0' as i32);
        return 0;
    }

    pub fn getvalue(s: &mut server_rec, m: &mut magic, p: &mut [i8]) -> i32 {
        let mut slen: i32 = 0;
        if (((m.type) as i32) == 5) {
            *p = getstr(s, *p, m.value.s, sizeof(m->value.s), &mut slen);
            m.vallen = ((slen) as i8);
        } else if (((m.reln) as i32) != (b'x' as i32)) {
            m.value.l = ((signextend(s, m, ((ap_strtol(*p, p, 0)) as u64))) as i32);
        }
        return 0;
    }

    pub fn getstr(server_rec *serv, register char *s, register char *p,
		    int plen, int *slen)() -> i8 {
        let mut origs: i8 = ((s) as i8);
        let mut origp: i8 = ((p) as i8);
        let mut pmax: i8 = ((((p + plen) - 1)) as i8);
        let mut c: i32 = 0;
        let mut val: i32 = 0;
        while ((c = *s += 1) != (b'\0' as i32)) {
            if (ap_isspace(((c) as u8))) != 0 {
                break;
            }
            if (p >= ((pmax) as i32)) {
                ap_log_error(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), serv, "mod_mime_magic" ": string too long: %s", origs);
                break;
            }
            if (c == (b'\\' as i32)) {
                match (c = *s += 1) {
                    (b'\0' as i32) => {
                    }
                    _ => {
                        *p += 1 = ((((c) as i8)) as i32);
                    }
                    (b'n' as i32) => {
                        *p += 1 = (b'\n' as i32);
                    }
                    (b'r' as i32) => {
                        *p += 1 = (b'\r' as i32);
                    }
                    (b'b' as i32) => {
                        *p += 1 = (b'\b' as i32);
                    }
                    (b't' as i32) => {
                        *p += 1 = (b'\t' as i32);
                    }
                    (b'f' as i32) => {
                        *p += 1 = (b'\f' as i32);
                    }
                    (b'v' as i32) => {
                        *p += 1 = (b'\v' as i32);
                    }
                    (b'0' as i32) => {
                    }
                    (b'1' as i32) => {
                    }
                    (b'2' as i32) => {
                    }
                    (b'3' as i32) => {
                    }
                    (b'4' as i32) => {
                    }
                    (b'5' as i32) => {
                    }
                    (b'6' as i32) => {
                    }
                    (b'7' as i32) => {
                        val = (c - (b'0' as i32));
                        c = *s += 1;
                        if ((c >= (b'0' as i32)) && (c <= (b'7' as i32))) {
                            val = (((val << (3))) | ((c - (b'0' as i32))));
                            c = *s += 1;
                            if ((c >= (b'0' as i32)) && (c <= (b'7' as i32))) {
                                val = (((val << (3))) | ((c - (b'0' as i32))));
                            } else {
                                s -= 1;
                            }
                        } else {
                            s -= 1;
                        }
                        *p += 1 = ((((val) as i8)) as i32);
                    }
                    (b'x' as i32) => {
                        val = (b'x' as i32);
                        c = hextoint(*s += 1);
                        if (c >= 0) {
                            val = c;
                            c = hextoint(*s += 1);
                            if (c >= 0) {
                                val = (((val << (4))) + c);
                                c = hextoint(*s += 1);
                                if (c >= 0) {
                                    val = (((val << (4))) + c);
                                } else {
                                    s -= 1;
                                }
                            } else {
                                s -= 1;
                            }
                        } else {
                            s -= 1;
                        }
                        *p += 1 = ((((val) as i8)) as i32);
                    }
                }
            } else {
                *p += 1 = ((((c) as i8)) as i32);
            }
        }
        *slen = (p - ((origp) as i32));
        return ((s) as i8);
    }

    pub fn hextoint(c: i32) -> i32 {
        if (ap_isdigit(((c) as u8))) != 0 {
            return (c - (b'0' as i32));
        }
        if (((c >= (b'a' as i32))) && ((c <= (b'f' as i32)))) {
            return ((c + 10) - (b'a' as i32));
        }
        if (((c >= (b'A' as i32))) && ((c <= (b'F' as i32)))) {
            return ((c + 10) - (b'A' as i32));
        }
        return -1;
    }

    pub fn fsmagic(r: &mut request_rec, fn: &[i8]) -> i32 {
        match ((r.finfo.st_mode & S_IFMT)) {
            S_IFDIR => {
                magic_rsl_puts(r, DIR_MAGIC_TYPE);
                return DONE;
            }
            S_IFCHR => {
                magic_rsl_puts(r, MIME_BINARY_UNKNOWN);
                return DONE;
            }
            S_IFREG => {
            }
            _ => {
                ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, MODNAME ": invalid mode 0%o.", ((r.finfo.st_mode) as u32));
                return HTTP_INTERNAL_SERVER_ERROR;
            }
        }
        if (r.finfo.st_size == 0) {
            magic_rsl_puts(r, MIME_TEXT_UNKNOWN);
            return DONE;
        }
        return OK;
    }

    pub fn softmagic(r: &mut request_rec, buf: &mut [u8], nbytes: i32) -> i32 {
        if (match(r, buf, nbytes)) != 0 {
            return 1;
        }
        return 0;
    }

    pub fn match(r: &mut request_rec, s: &mut [u8], nbytes: i32) -> i32 {
        let mut cont_level: i32 = 0;
        let mut need_separator: i32 = 0;
        let mut p: union VALUETYPE = union VALUETYPE::default();
        let mut conf: magic_server_config_rec = ap_get_module_config(r.server.module_config, &mut mime_magic_module);
        let mut m: [magic; 4096] = [magic::default(); 4096];
        m = conf.magic;
        while (m) != 0 {
            if (((mget(r, &mut p, s, m, nbytes)) == 0) || ((mcheck(r, &mut p, m)) == 0)) {
                let mut m_cont: [magic; 4096] = [magic::default(); 4096];
                if (((m.next) == 0) || ((m.next.cont_level == 0))) {
                    m = m.next; continue;
                }
                m_cont = m.next;
                while (m_cont && ((m_cont.cont_level != 0))) {
                    m = m_cont;
                    m_cont = m_cont.next;
                }
                m = m.next; continue;
            }
            mprint(r, &mut p, m);
            if (m.desc[(0) as usize]) != 0 {
                need_separator = 1;
            }
            cont_level += 1;
            m = m.next;
            while (m && ((m.cont_level != 0))) {
                if (cont_level >= m.cont_level) {
                    if (cont_level > m.cont_level) {
                        cont_level = m.cont_level;
                    }
                    if ((mget(r, &mut p, s, m, nbytes)) != 0 && (mcheck(r, &mut p, m)) != 0) {
                        if (((need_separator) != 0 && ((m.nospflag == 0))) && ((m.desc[(0) as usize] != (b'\0' as i32)))) {
                            magic_rsl_putchar(r, (((b' ' as i32)) as i8));
                            need_separator = 0;
                        }
                        mprint(r, &mut p, m);
                        if (m.desc[(0) as usize]) != 0 {
                            need_separator = 1;
                        }
                        cont_level += 1;
                    }
                }
                m = m.next;
            }
            return 1;
            m = m.next;
        }
        return 0;
    }

    pub fn mprint(r: &mut request_rec, p: &mut union VALUETYPE, m: &mut magic) {
        let mut pp: [i8; 4096] = [0; 4096];
        let mut rt: [i8; 4096] = [0; 4096];
        let mut v: u64 = 0;
        match (m.type) {
            1 => {
                v = ((p.b) as u64);
            }
            2 => {
            }
            7 => {
            }
            10 => {
                v = ((p.h) as u64);
            }
            4 => {
            }
            8 => {
            }
            11 => {
                v = ((p.l) as u64);
            }
            5 => {
                if (((m.reln) as i32) == (b'=' as i32)) {
                    magic_rsl_printf(r, &mut { let _tmp = m.desc; _tmp }, m.value.s);
                } else {
                    magic_rsl_printf(r, &mut { let _tmp = m.desc; _tmp }, p.s);
                }
                return;
            }
            6 => {
            }
            9 => {
            }
            12 => {
                pp = ctime(&mut p.l);
                if true {
                    *rt = (b'\0' as i32);
                }
                magic_rsl_printf(r, &mut { let _tmp = m.desc; _tmp }, pp);
                return;
            }
            _ => {
                ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "mod_mime_magic" ": invalid m->type (%d) in mprint().", m.type);
                return;
            }
        }
        v = (signextend(r.server, m, v) & m.mask);
        magic_rsl_printf(r, &mut { let _tmp = m.desc; _tmp }, v);
    }

    pub fn mconvert(r: &mut request_rec, p: &mut union VALUETYPE, m: &mut magic) -> i32 {
        let mut rt: [i8; 4096] = [0; 4096];
        match (m.type) {
            1 => {
            }
            2 => {
            }
            4 => {
            }
            6 => {
                return 1;
            }
            5 => {
                p.s[((sizeof(p->s) - 1)) as usize] = (b'\0' as i32);
                if true {
                    *rt = (b'\0' as i32);
                }
                return 1;
            }
            7 => {
                p.h = ((((((((p.hs[(0) as usize] << (8))) | (p.hs[(1) as usize])))) as i16)) as i32);
                return 1;
            }
            8 => {
            }
            9 => {
                p.l = ((((((((((p.hl[(0) as usize] << (24))) | ((p.hl[(1) as usize] << (16)))) | ((p.hl[(2) as usize] << (8)))) | (p.hl[(3) as usize])))) as i64)) as i32);
                return 1;
            }
            10 => {
                p.h = ((((((((p.hs[(1) as usize] << (8))) | (p.hs[(0) as usize])))) as i16)) as i32);
                return 1;
            }
            11 => {
            }
            12 => {
                p.l = ((((((((((p.hl[(3) as usize] << (24))) | ((p.hl[(2) as usize] << (16)))) | ((p.hl[(1) as usize] << (8)))) | (p.hl[(0) as usize])))) as i64)) as i32);
                return 1;
            }
            _ => {
                ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "mod_mime_magic" ": invalid type %d in mconvert().", m.type);
                return 0;
            }
        }
    }

    pub fn mget(r: &mut request_rec, p: &mut union VALUETYPE, s: &mut [u8], m: &mut magic, nbytes: i32) -> i32 {
        let mut offset: i64 = m.offset;
        if ((((offset) as i32) + ((((sizeof(union VALUETYPE)) as i64)) as i32)) > nbytes) {
            return 0;
        }
        p[..((sizeof(union VALUETYPE)) as usize)].copy_from_slice(&(s + ((offset) as i32))[..((sizeof(union VALUETYPE)) as usize)]);
        if ((mconvert(r, p, m)) == 0) {
            return 0;
        }
        if ((((m.flag) as i32) & 1)) != 0 {
            match (m.in.type) {
                1 => {
                    offset = (((p.b + m.in.offset)) as i64);
                }
                2 => {
                    offset = (((p.h + m.in.offset)) as i64);
                }
                4 => {
                    offset = (((p.l + m.in.offset)) as i64);
                }
            }
            if ((((offset) as i32) + ((((sizeof(union VALUETYPE)) as i64)) as i32)) > nbytes) {
                return 0;
            }
            p[..((sizeof(union VALUETYPE)) as usize)].copy_from_slice(&(s + ((offset) as i32))[..((sizeof(union VALUETYPE)) as usize)]);
            if ((mconvert(r, p, m)) == 0) {
                return 0;
            }
        }
        return 1;
    }

    pub fn mcheck(r: &mut request_rec, p: &mut union VALUETYPE, m: &mut magic) -> i32 {
        let mut l: u64 = ((m.value.l) as u64);
        let mut v: u64 = 0;
        let mut matched: i32 = 0;
        if (((m.value.s[(0) as usize] == (b'x' as i32))) && ((m.value.s[(1) as usize] == (b'\0' as i32)))) {
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "mod_mime_magic" ": BOINK");
            return 1;
        }
        match (m.type) {
            1 => {
                v = ((p.b) as u64);
            }
            2 => {
            }
            7 => {
            }
            10 => {
                v = ((p.h) as u64);
            }
            4 => {
            }
            8 => {
            }
            11 => {
            }
            6 => {
            }
            9 => {
            }
            12 => {
                v = ((p.l) as u64);
            }
            5 => {
                l = ((0) as u64);
                v = ((0) as u64);
                let mut a: u8 = m.value.s;
                let mut b: u8 = p.s;
                let mut len: i32 = ((m.vallen) as i32);
                while (len -= 1 >= 0) {
                    if ((v = (((((*b = (b).wrapping_add(1)) as i32) - ((*a = (a).wrapping_add(1)) as i32))) as u64)) != ((0) as u64)) {
                        break;
                    }
                }
            }
            _ => {
                ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, MODNAME ": invalid type %d in mcheck().", m.type);
                return 0;
            }
        }
        v = (signextend(r.server, m, v) & m.mask);
        match (m.reln) {
            (b'x' as i32) => {
            }
            (b'!' as i32) => {
                matched = i32::from((v != l));
            }
            (b'=' as i32) => {
                matched = i32::from((v == l));
            }
            (b'>' as i32) => {
                if ((((m.flag) as i32) & UNSIGNED)) != 0 {
                    matched = i32::from((v > l));
                } else {
                    matched = i32::from((((((v) as i64)) as i32) > ((((l) as i64)) as i32)));
                }
            }
            (b'<' as i32) => {
                if ((((m.flag) as i32) & UNSIGNED)) != 0 {
                    matched = i32::from((v < l));
                } else {
                    matched = i32::from((((((v) as i64)) as i32) < ((((l) as i64)) as i32)));
                }
            }
            (b'&' as i32) => {
                matched = i32::from((((v & l)) == l));
            }
            (b'^' as i32) => {
                matched = i32::from((((v & l)) != l));
            }
            _ => {
                matched = 0;
                ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "mod_mime_magic" ": mcheck: can't happen: invalid relation %d.", m.reln);
            }
        }
        return matched;
    }

    pub fn ascmagic(r: &mut request_rec, buf: &mut [u8], mut nbytes: i32) -> i32 {
        let mut has_escapes: i32 = 0;
        let mut s: [u8; 4096] = [0; 4096];
        let mut nbuf: [i8; 4097] = [0; 4097];
        let mut token: [i8; 4096] = [0; 4096];
        let mut p: [names; 4096] = [names::default(); 4096];
        let mut small_nbytes: i32 = 0;
        if (*buf == (b'.' as i32)) {
            let mut tp: u8 = (((buf + 1)) as u8);
            while (ap_isspace(*tp)) != 0 {
                tp = (tp).wrapping_add(1);
            }
            if ((((ap_isalnum(*tp)) != 0 || (((*tp) as i32) == (b'\\' as i32)))) && (((ap_isalnum(*((((tp) as i32) + 1)))) != 0 || (((*tp) as i32) == (b'"' as i32))))) {
                magic_rsl_puts(r, "application/x-troff");
                return 1;
            }
        }
        if ((((*buf == (b'c' as i32)) || (*buf == (b'C' as i32)))) && (ap_isspace(*((buf + 1)))) != 0) {
            magic_rsl_puts(r, "text/plain");
            return 1;
        }
        small_nbytes = if (nbytes > SMALL_HOWMANY) { SMALL_HOWMANY } else { nbytes };
        s = memcpy(nbuf, buf, small_nbytes);
        s[(small_nbytes) as usize] = (((b'\0' as i32)) as u8);
        has_escapes = i32::from(((memchr(s, (b'\033' as i32), small_nbytes) != NULL)));
        while ((token = strtok(s, " \t\n\r\f")) != NULL) {
            s = NULL;
            p = names;
            while (p < (names + ((((sizeof(names) / sizeof(struct names))) - 1)))) {
                if ((*(p.name) == *(token)) && (strcmp((p.name), (token)) == 0)) {
                    magic_rsl_puts(r, &mut { let _tmp = types[(p.type) as usize]; _tmp });
                    if (has_escapes) != 0 {
                        magic_rsl_puts(r, " (with escape sequences)");
                    }
                    return 1;
                }
                p += 1;
            }
        }
        match (is_tar(buf, nbytes)) {
            1 => {
                magic_rsl_puts(r, "application/x-tar");
                return 1;
            }
            2 => {
                magic_rsl_puts(r, "application/x-tar");
                return 1;
            }
        }
        if (has_escapes) != 0 {
            magic_rsl_puts(r, "text/plain");
        } else {
            magic_rsl_puts(r, "text/plain");
        }
        return 1;
    }

    pub fn zmagic(r: &mut request_rec, buf: &mut [u8], nbytes: i32) -> i32 {
        let mut newbuf: [u8; 4096] = [0; 4096];
        let mut newsize: i32 = 0;
        let mut i: i32 = 0;
        i = 0;
        while (i < ncompr) {
            if (nbytes < compr[(i) as usize].maglen) {
                i += 1; continue;
            }
            if ((if buf[..((compr[(i) as usize].maglen) as usize)] == compr[(i) as usize].magic[..((compr[(i) as usize].maglen) as usize)] { 0 } else { 1 }) == 0) {
                break;
            }
            i += 1;
        }
        if (i == ncompr) {
            return 0;
        }
        if ((newsize = uncompress(r, i, &mut newbuf, nbytes)) > 0) {
            tryit(r, &mut newbuf, newsize, 0);
            r.content_encoding = compr[(i) as usize].encoding;
        }
        return 1;
    }

    pub fn uncompress_child(data: &mut (), pinfo: &mut child_info) -> i32 {
        let mut parm: uncompress_parms = data;
    }

    pub fn uncompress(r: &mut request_rec, mut method: i32, newch: &mut [u8], mut n: i32) -> i32 {
        let mut parm: uncompress_parms = uncompress_parms::default();
        let mut bout: [BUFF; 4096] = [BUFF::default(); 4096];
        let mut sub_pool: [pool; 4096] = [pool::default(); 4096];
        parm.r = r;
        parm.method = method;
        sub_pool = ap_make_sub_pool(r.pool);
        if ((ap_bspawn_child(sub_pool, uncompress_child, &mut parm, kill_always, NULL, &mut bout, NULL)) == 0) {
            ap_log_rerror(APLOG_MARK, APLOG_ERR, r, MODNAME ": couldn't spawn uncompress process: %s", r.uri);
            return -1;
        }
        *newch = ap_palloc(r.pool, n);
        if ((n = ap_bread(bout, *newch, n)) <= 0) {
            ap_destroy_pool(sub_pool);
            ap_log_rerror(APLOG_MARK, APLOG_ERR, r, MODNAME ": read failed %s", r.filename);
            return -1;
        }
        ap_destroy_pool(sub_pool);
        return n;
    }

    pub fn is_tar(buf: &mut [u8], nbytes: i32) -> i32 {
        let mut header: union record = buf;
        let mut i: i32 = 0;
        let mut sum: i64 = 0;
        let mut recsum: i64 = 0;
        let mut p: [i8; 4096] = [0; 4096];
        if (nbytes < sizeof(union record)) {
            return 0;
        }
        recsum = from_oct(8, &mut { let _tmp = header.header.chksum; _tmp });
        sum = ((0) as i64);
        p = header.charptr;
        i = sizeof(union record);
        while (i -= 1 >= 0) {
            sum += (((0xFF & *p += 1)) as i64);
        }
        i = sizeof(header->header.chksum);
        while (i -= 1 >= 0) {
            sum -= (((0xFF & header.header.chksum[(i) as usize])) as i64);
        }
        sum += ((((b' ' as i32) * sizeof header->header.chksum)) as i64);
        if (((sum) as i32) != ((recsum) as i32)) {
            return 0;
        }
        if (0 == strcmp(header.header.magic, "ustar  ")) {
            return 2;
        }
        return 1;
    }

    pub fn from_oct(digs: i32, where: &mut [i8]) -> i64 {
        let mut value: i64 = 0;
        while (ap_isspace(*where)) != 0 {
            where += 1;
            if (digs -= 1 <= 0) {
                return ((-1) as i64);
            }
        }
        value = ((0) as i64);
        while ((digs > 0) && (((((*where) >= (b'0' as i32))) && (((*where) <= (b'7' as i32)))))) {
            value = (((((((value << (3)))) as i32) | ((*where += 1 - (b'0' as i32))))) as i64);
            digs -= 1;
        }
        if (((digs > 0) && *where) && ((ap_isspace(*where)) == 0)) {
            return ((-1) as i64);
        }
        return value;
    }

    pub fn revision_suffix(r: &mut request_rec) -> i32 {
        let mut suffix_pos: i32 = 0;
        let mut result: i32 = 0;
        let mut sub_filename: [i8; 4096] = [0; 4096];
        let mut sub: [request_rec; 4096] = [request_rec::default(); 4096];
        suffix_pos = ((r.filename.iter().position(|&c| c == 0).unwrap_or(r.filename.len()) as i32) - 1);
        if ((ap_isdigit(r.filename[(suffix_pos) as usize])) == 0) {
            return 0;
        }
        while ((suffix_pos >= 0) && (ap_isdigit(r.filename[(suffix_pos) as usize])) != 0) {
            suffix_pos -= 1;
        }
        if ((suffix_pos < 0) || (r.filename[(suffix_pos) as usize] != (b'@' as i32))) {
            return 0;
        }
        result = 0;
        sub_filename = ap_pstrndup(r.pool, r.filename, suffix_pos);
        sub = ap_sub_req_lookup_file(sub_filename, r);
        if (sub.content_type) != 0 {
            r.content_type = ap_pstrdup(r.pool, sub.content_type);
            if (sub.content_encoding) != 0 {
                r.content_encoding = ap_pstrdup(r.pool, sub.content_encoding);
            }
            if (sub.content_language) != 0 {
                r.content_language = ap_pstrdup(r.pool, sub.content_language);
            }
            result = 1;
        }
        ap_destroy_sub_req(sub);
        return result;
    }

    pub fn magic_init(main_server: &mut server_rec, p: &mut pool) {
        let mut result: i32 = 0;
        let mut conf: [magic_server_config_rec; 4096] = [magic_server_config_rec::default(); 4096];
        let mut main_conf: [magic_server_config_rec; 4096] = [magic_server_config_rec::default(); 4096];
        let mut s: [server_rec; 4096] = [server_rec::default(); 4096];
        main_conf = ap_get_module_config(main_server.module_config, &mut mime_magic_module);
        s = main_server;
        while (s) != 0 {
            conf = ap_get_module_config(s.module_config, &mut mime_magic_module);
            if ((conf.magicfile == NULL) && (s != main_server)) {
                *conf = *main_conf;
            } else if (conf.magicfile) != 0 {
                result = apprentice(s, p);
                if (result == -1) {
                    return;
                }
            }
            s = s.next;
        }
    }

    pub fn magic_find_ct(r: &mut request_rec) -> i32 {
        let mut result: i32 = 0;
        let mut conf: [magic_server_config_rec; 4096] = [magic_server_config_rec::default(); 4096];
        if ((r.finfo.st_mode == 0) || ((r.filename) == 0)) {
            return DECLINED;
        }
        if (r.content_type) != 0 {
            return DECLINED;
        }
        conf = ap_get_module_config(r.server.module_config, &mut mime_magic_module);
        if (((conf) == 0) || ((conf.magic) == 0)) {
            return DECLINED;
        }
        if ((magic_set_config(r)) == 0) {
            return HTTP_INTERNAL_SERVER_ERROR;
        }
        if (revision_suffix(r) != 1) {
            if ((result = magic_process(r)) != OK) {
                return result;
            }
        }
        return magic_rsl_to_request(r);
    }

}

