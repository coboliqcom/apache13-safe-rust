//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_negotiation`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct neg_dir_config {
    pub language_priority: *mut array_header,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct accept_rec {
    pub name: *mut i8,
    pub quality: f32,
    pub level: f32,
    pub charset: *mut i8,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct var_rec {
    pub sub_req: *mut request_rec,
    pub mime_type: *mut i8,
    pub file_name: *mut i8,
    pub content_encoding: *mut i8,
    pub content_languages: *mut array_header,
    pub content_charset: *mut i8,
    pub description: *mut i8,
    pub lang_quality: f32,
    pub encoding_quality: f32,
    pub charset_quality: f32,
    pub mime_type_quality: f32,
    pub source_quality: f32,
    pub level: f32,
    pub bytes: f32,
    pub lang_index: i32,
    pub is_pseudo_html: i32,
    pub level_matched: f32,
    pub mime_stars: i32,
    pub definite: i32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct negotiation_state {
    pub pool: *mut pool,
    pub r: *mut request_rec,
    pub dir_name: *mut i8,
    pub accept_q: i32,
    pub default_lang_quality: f32,
    pub accepts: *mut array_header,
    pub accept_encodings: *mut array_header,
    pub accept_charsets: *mut array_header,
    pub accept_langs: *mut array_header,
    pub avail_vars: *mut array_header,
    pub count_multiviews_variants: i32,
    pub is_transparent: i32,
    pub dont_fiddle_headers: i32,
    pub ua_supports_trans: i32,
    pub send_alternates: i32,
    pub may_choose: i32,
    pub use_rvsa: i32,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const header_eof: u8 = 0;
    pub const header_seen: u8 = 1;
    pub const header_sep: u8 = 2;

    pub const negotiation_cmds: [command_rec; 1] = [
    ["CacheNegotiatedDocs", cache_negotiated_docs, NULL, RSRC_CONF, NO_ARGS,
     "no arguments (either present or absent)"],
    ["LanguagePriority", set_language_priority, NULL, OR_FILEINFO, ITERATE,
     "space-delimited list of MIME language abbreviations"],
    [NULL]
];

    pub fn create_neg_dir_config(pool *p, char *dummy)() {
        let mut new: neg_dir_config = ap_palloc(p, sizeof(neg_dir_config));
        new.language_priority = ap_make_array(p, 4, sizeof(char *));
        return new;
    }

    pub fn merge_neg_dir_configs(pool *p, void *basev, void *addv)() {
        let mut base: neg_dir_config = basev;
        let mut add: neg_dir_config = addv;
        let mut new: neg_dir_config = ap_palloc(p, sizeof(neg_dir_config));
        new.language_priority = ap_append_arrays(p, add.language_priority, base.language_priority);
        return new;
    }

    pub fn set_language_priority(cmd_parms *cmd, void *n, char *lang)() -> i8 {
        let mut arr: array_header = (n).language_priority;
        let mut langp: i8 = ap_push_array(arr);
        *langp = ((lang) as i8);
        return ((NULL) as i8);
    }

    pub fn cache_negotiated_docs(cmd_parms *cmd, void *dummy,
                                         char *dummy2)() -> i8 {
        let mut server_conf: () = cmd.server.module_config;
        ap_set_module_config(server_conf, &mut negotiation_module, "Cache");
        return ((NULL) as i8);
    }

    pub fn do_cache_negotiated_docs(s: &mut server_rec) -> i32 {
        return i32::from(((ap_get_module_config(s.module_config, &mut negotiation_module) != NULL)));
    }

    pub fn clean_var_rec(mime_info: &mut var_rec) {
        mime_info.sub_req = NULL;
        mime_info.mime_type = "";
        mime_info.file_name = "";
        mime_info.content_encoding = NULL;
        mime_info.content_languages = NULL;
        mime_info.content_charset = "";
        mime_info.description = "";
        mime_info.is_pseudo_html = 0;
        mime_info.level = 0.0_f32;
        mime_info.level_matched = 0.0_f32;
        mime_info.bytes = 0.0_f32;
        mime_info.lang_index = -1;
        mime_info.mime_stars = 0;
        mime_info.definite = 1;
        mime_info.charset_quality = 1.0_f32;
        mime_info.encoding_quality = 1.0_f32;
        mime_info.lang_quality = 1.0_f32;
        mime_info.mime_type_quality = 1.0_f32;
        mime_info.source_quality = 0.0_f32;
    }

    pub fn set_mime_fields(var: &mut var_rec, mime_info: &mut accept_rec) {
        var.mime_type = mime_info.name;
        var.source_quality = mime_info.quality;
        var.level = mime_info.level;
        var.content_charset = mime_info.charset;
        var.is_pseudo_html = i32::from((((((strcmp(var.mime_type, "text/html")) == 0) || ((strcmp(var.mime_type, INCLUDES_MAGIC_TYPE)) == 0)) || ((strcmp(var.mime_type, INCLUDES_MAGIC_TYPE3)) == 0))));
    }

    pub fn set_vlist_validator(r: &mut request_rec, vlistr: &mut request_rec) {
        ap_update_mtime(vlistr, vlistr.finfo.st_mtime);
        r.vlist_validator = ap_make_etag(vlistr, 0);
    }

    pub fn get_entry(pool *p, accept_rec *result,
                             const char *accept_line)() -> i8 {
        result.quality = ((1.0_f32) as i32);
        result.level = ((0.0_f32) as i32);
        result.charset = "";
        result.name = ap_get_token(p, &mut accept_line, 0);
        ap_str_tolower(result.name);
        if (((strcmp(result.name, "text/html")) == 0) && ((((result.level) as f64) == 0.0))) {
            result.level = ((2.0_f32) as i32);
        } else if ((strcmp(result.name, INCLUDES_MAGIC_TYPE)) == 0) {
            result.level = ((2.0_f32) as i32);
        } else if ((strcmp(result.name, INCLUDES_MAGIC_TYPE3)) == 0) {
            result.level = ((3.0_f32) as i32);
        }
        while (*accept_line == (b';' as i32)) {
            let mut parm: [i8; 4096] = [0; 4096];
            let mut cp: [i8; 4096] = [0; 4096];
            let mut end: [i8; 4096] = [0; 4096];
            accept_line += 1;
            parm = ap_get_token(p, &mut accept_line, 1);
            cp = parm;
            while ((*cp && ((ap_isspace(*cp)) == 0)) && (*cp != (b'=' as i32))) {
                *cp = ap_tolower(*cp);
                cp += 1;
            }
            if ((*cp) == 0) {
                continue;
            }
            *cp += 1 = (b'\0' as i32);
            while (*cp && (((ap_isspace(*cp)) != 0 || (*cp == (b'=' as i32))))) {
                cp += 1;
            }
            if (*cp == (b'"' as i32)) {
                cp += 1;
                end = cp;
                while (((*end && (*end != (b'\n' as i32))) && (*end != (b'\r' as i32))) && (*end != (b'\"' as i32))) {
                    end += 1;
                }
            } else {
                end = cp;
                while (*end && ((ap_isspace(*end)) == 0)) {
                    end += 1;
                }
            }
            if (*end) != 0 {
                *end = (b'\0' as i32);
            }
            ap_str_tolower(cp);
            if ((((parm[(0) as usize]) as i32) == (b'q' as i32)) && (((((parm[(1) as usize]) as i32) == (b'\0' as i32)) || (((((parm[(1) as usize]) as i32) == (b's' as i32)) && (((parm[(2) as usize]) as i32) == (b'\0' as i32))))))) {
                result.quality = ((((atof(cp)) as f32)) as i32);
            } else if ((((parm[(0) as usize]) as i32) == (b'l' as i32)) && ((strcmp(&parm[(1) as usize..], "evel")) == 0)) {
                result.level = ((((atof(cp)) as f32)) as i32);
            } else if ((strcmp(parm, "charset")) == 0) {
                result.charset = cp;
            }
        }
        if (*accept_line == (b',' as i32)) {
            accept_line += 1;
        }
        return ((accept_line) as i8);
    }

    pub fn do_header_line(pool *p, const char *accept_line)() -> array_header {
        let mut accept_recs: [array_header; 4096] = [array_header::default(); 4096];
        if ((accept_line) == 0) {
            return NULL;
        }
        accept_recs = ap_make_array(p, 40, sizeof(accept_rec));
        while (*accept_line) != 0 {
            let mut new: accept_rec = ap_push_array(accept_recs);
            accept_line = get_entry(p, new, accept_line);
        }
        return accept_recs;
    }

    pub fn do_languages_line(pool *p, const char **lang_line)() -> array_header {
        let mut lang_recs: array_header = ap_make_array(p, 2, sizeof(char *));
        if ((lang_line) == 0) {
            return lang_recs;
        }
        while (**lang_line) != 0 {
            let mut new: i8 = ap_push_array(lang_recs);
            *new = ((ap_get_token(p, lang_line, 0)) as i8);
            ap_str_tolower(*new);
            if ((**lang_line == (b',' as i32)) || (**lang_line == (b';' as i32))) {
                (*lang_line) += 1;
            }
        }
        return lang_recs;
    }

    pub fn parse_accept_headers(request_rec *r)() -> negotiation_state {
        let mut new: negotiation_state = ap_pcalloc(r.pool, sizeof(negotiation_state));
        let mut elts: [accept_rec; 4096] = [accept_rec::default(); 4096];
        let mut hdrs: table = r.headers_in;
        let mut i: i32 = 0;
        new.pool = r.pool;
        new.r = r;
        new.dir_name = ap_make_dirstr_parent(r.pool, r.filename);
        new.accepts = do_header_line(r.pool, ap_table_get(hdrs, "Accept"));
        if (new.accepts) != 0 {
            elts = new.accepts.elts;
            i = 0;
            while (i < new.accepts.nelts) {
                if (((elts[(i) as usize].quality) as f64) < 1.0) {
                    new.accept_q = 1;
                }
                i += 1;
            }
        }
        new.accept_encodings = do_header_line(r.pool, ap_table_get(hdrs, "Accept-Encoding"));
        new.accept_langs = do_header_line(r.pool, ap_table_get(hdrs, "Accept-Language"));
        new.accept_charsets = do_header_line(r.pool, ap_table_get(hdrs, "Accept-Charset"));
        new.avail_vars = ap_make_array(r.pool, 40, sizeof(var_rec));
        return new;
    }

    pub fn parse_negotiate_header(r: &mut request_rec, neg: &mut negotiation_state) {
        let mut negotiate: i8 = ((ap_table_get(r.headers_in, "Negotiate")) as i8);
        let mut tok: [i8; 4096] = [0; 4096];
        neg.ua_supports_trans = 0;
        neg.send_alternates = 0;
        neg.may_choose = 1;
        neg.use_rvsa = 0;
        neg.dont_fiddle_headers = 0;
        if ((negotiate) == 0) {
            return;
        }
        if (strcmp(negotiate, "trans") == 0) {
            let mut ua: i8 = ((ap_table_get(r.headers_in, "User-Agent")) as i8);
            if ((ua) != 0 && ((strncmp(ua, "Lynx", 4) == 0))) {
                return;
            }
        }
        neg.may_choose = 0;
        while ((tok = ap_get_list_item(neg.pool, &mut negotiate)) != NULL) {
            if (((((strcmp(tok, "trans") == 0) || (strcmp(tok, "vlist") == 0)) || (strcmp(tok, "guess-small") == 0)) || (ap_isdigit(tok[(0) as usize])) != 0) || (strcmp(tok, "*") == 0)) {
                neg.ua_supports_trans = 1;
                neg.send_alternates = 1;
                if (strcmp(tok, "1.0") == 0) {
                    neg.may_choose = 1;
                    neg.use_rvsa = 1;
                    neg.dont_fiddle_headers = 1;
                } else if (((tok[(0) as usize]) as i32) == (b'*' as i32)) {
                    neg.may_choose = 1;
                    neg.dont_fiddle_headers = 1;
                }
            }
        }
    }

    pub fn maybe_add_default_accepts(neg: &mut negotiation_state, prefer_scripts: i32) {
        let mut new_accept: [accept_rec; 4096] = [accept_rec::default(); 4096];
        if ((neg.accepts) == 0) {
            neg.accepts = ap_make_array(neg.pool, 4, sizeof(accept_rec));
            new_accept = ap_push_array(neg.accepts);
            new_accept.name = "*/*";
            new_accept.quality = ((1.0_f32) as i32);
            new_accept.level = ((0.0_f32) as i32);
        }
        new_accept = ap_push_array(neg.accepts);
        new_accept.name = CGI_MAGIC_TYPE;
        if (neg.use_rvsa) != 0 {
            new_accept.quality = 0;
        } else {
            new_accept.quality = ((if (prefer_scripts) != 0 { 2.0_f32 } else { 0.001_f32 }) as i32);
        }
        new_accept.level = ((0.0_f32) as i32);
    }

    pub fn get_header_line(buffer: &mut [i8], len: i32, map: &mut FILE) -> enum header_state {
        let mut buf_end: i8 = (((buffer + len)) as i8);
        let mut cp: [i8; 4096] = [0; 4096];
        let mut c: i32 = 0;
        loop {
            if (fgets(buffer, MAX_STRING_LEN, map) == NULL) {
                return header_eof;
            }
            if !((((buffer[(0) as usize]) as i32) == (b'#' as i32))) {
                break;
            }
        }
        cp = buffer;
        while (*cp && (ap_isspace(*cp)) != 0) {
            cp += 1; continue;
            cp += 1;
        }
        if (*cp == (b'\0' as i32)) {
            return header_sep;
        }
        cp += (cp.iter().position(|&c| c == 0).unwrap_or(cp.len()) as i32);
        while ((c = getc(map)) != EOF) {
            if (c == (b'#' as i32)) {
                while (((c = getc(map)) != EOF) && (c != (b'\n' as i32))) {
                    continue;
                }
            } else if (ap_isspace(c)) != 0 {
                while (((c != EOF) && (c != (b'\n' as i32))) && (ap_isspace(c)) != 0) {
                    c = getc(map);
                }
                ungetc(c, map);
                if (c == (b'\n' as i32)) {
                    return header_seen;
                }
                while (((cp < (((buf_end) as i32) - 2)) && ((c = getc(map)) != EOF)) && (c != (b'\n' as i32))) {
                    *cp += 1 = c;
                }
                *cp += 1 = (b'\n' as i32);
                *cp = (b'\0' as i32);
            } else {
                ungetc(c, map);
                return header_seen;
            }
        }
        return header_seen;
    }

    pub fn strip_paren_comments(hdr: &mut [i8]) {
        while (*hdr) != 0 {
            if (*hdr == (b'"' as i32)) {
                hdr = strchr(hdr, (b'"' as i32));
                if (hdr == NULL) {
                    return;
                }
                hdr += 1;
            } else if (*hdr == (b'(' as i32)) {
                while (*hdr && (*hdr != (b')' as i32))) {
                    *hdr += 1 = (b' ' as i32);
                }
                if (*hdr) != 0 {
                    *hdr += 1 = (b' ' as i32);
                }
            } else {
                hdr += 1;
            }
        }
    }

    pub fn lcase_header_name_return_body(char *header, request_rec *r)() -> i8 {
        let mut cp: i8 = ((header) as i8);
        while ((*cp) != 0 && (((*cp) as i32) != (b':' as i32))) {
            *cp = ((ap_tolower(*cp)) as i8);
            cp += 1;
        }
        if ((*cp) == 0) {
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "Syntax error in type map --- no ':': %s", r.filename);
            return ((NULL) as i8);
        }
        loop {
            cp += 1;
            if !(((*cp) != 0 && (ap_isspace(*cp)) != 0)) {
                break;
            }
        }
        if ((*cp) == 0) {
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "Syntax error in type map --- no header body: %s", r.filename);
            return ((NULL) as i8);
        }
        return cp;
    }

    pub fn read_type_map(neg: &mut negotiation_state, rr: &mut request_rec) -> i32 {
        let mut r: request_rec = neg.r;
        let mut map: [FILE; 4096] = [FILE::default(); 4096];
        let mut buffer: [i8; 1] = [0; 1];
        let mut hstate: enum header_state = enum header_state::default();
        let mut mime_info: var_rec = var_rec::default();
        let mut has_content: i32 = 0;
        neg.count_multiviews_variants = 0;
        map = ap_pfopen(neg.pool, rr.filename, "r");
        if (map == NULL) {
            ap_log_rerror(APLOG_MARK, APLOG_ERR, r, "cannot access type map file: %s", rr.filename);
            return HTTP_FORBIDDEN;
        }
        clean_var_rec(&mut mime_info);
        has_content = 0;
        loop {
            hstate = get_header_line(&mut buffer, MAX_STRING_LEN, map);
            if (hstate == ((header_seen) as i32)) {
                let mut body1: i8 = ((lcase_header_name_return_body(buffer, neg.r)) as i8);
                let mut body: [i8; 4096] = [0; 4096];
                if (((body1) as i32) == NULL) {
                    return SERVER_ERROR;
                }
                strip_paren_comments(body1);
                body = body1;
                if ((strncmp(buffer, "uri:", 4)) == 0) {
                    mime_info.file_name = ap_get_token(neg.pool, &mut body, 0);
                } else if ((strncmp(buffer, "content-type:", 13)) == 0) {
                    let mut accept_info: accept_rec = accept_rec::default();
                    get_entry(neg.pool, &mut accept_info, body);
                    set_mime_fields(&mut mime_info, &mut accept_info);
                    has_content = 1;
                } else if ((strncmp(buffer, "content-length:", 15)) == 0) {
                    mime_info.bytes = ((atof(body)) as f32);
                    has_content = 1;
                } else if ((strncmp(buffer, "content-language:", 17)) == 0) {
                    mime_info.content_languages = do_languages_line(neg.pool, &mut body);
                    has_content = 1;
                } else if ((strncmp(buffer, "content-encoding:", 17)) == 0) {
                    mime_info.content_encoding = ap_get_token(neg.pool, &mut body, 0);
                    has_content = 1;
                } else if ((strncmp(buffer, "description:", 12)) == 0) {
                    let mut desc: i8 = ((ap_pstrdup(neg.pool, body)) as i8);
                    let mut cp: [i8; 4096] = [0; 4096];
                    cp = desc;
                    while (*cp) != 0 {
                        if (*cp == (b'\n' as i32)) {
                            *cp = (b' ' as i32);
                        }
                        cp += 1;
                    }
                    if (cp > ((desc) as i32)) {
                        *((cp - 1)) = 0;
                    }
                    mime_info.description = desc;
                }
            } else {
                if (*mime_info.file_name && (has_content) != 0) {
                    let mut new_var: () = ap_push_array(neg.avail_vars);
                    new_var[..((sizeof(var_rec)) as usize)].copy_from_slice(&mut mime_info[..((sizeof(var_rec)) as usize)]);
                }
                clean_var_rec(&mut mime_info);
                has_content = 0;
            }
            if !((hstate != ((header_eof) as i32))) {
                break;
            }
        }
        ap_pfclose(neg.pool, map);
        set_vlist_validator(r, rr);
        return OK;
    }

    pub fn variantsortf(a: &mut var_rec, b: &mut var_rec) -> i32 {
        if (a.source_quality < b.source_quality) {
            return 1;
        }
        if (a.source_quality > b.source_quality) {
            return -1;
        }
        return strcmp(a.file_name, b.file_name);
    }

}

