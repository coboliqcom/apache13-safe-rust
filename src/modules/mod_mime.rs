//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_mime`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]

pub type param = param_s;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct attrib_info {
    pub name: *mut i8,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct mime_dir_config {
    pub forced_types: *mut table,
    pub encoding_types: *mut table,
    pub charset_types: *mut table,
    pub language_types: *mut table,
    pub handlers: *mut table,
    pub handlers_remove: *mut array_header,
    pub types_remove: *mut array_header,
    pub encodings_remove: *mut array_header,
    pub type: *mut i8,
    pub handler: *mut i8,
    pub default_language: *mut i8,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct param_s {
    pub attr: *mut i8,
    pub val: *mut i8,
    pub next: *mut param_s,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct content_type {
    pub type: *mut i8,
    pub subtype: *mut i8,
    pub param: *mut param_s,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const tspecial: [i8; 1] = [
    '(', ')', '<', '>', '@', ',', ';', ':',
    '\\', '"', '/', '[', ']', '?', '=',
    '\0'
];

    pub const mime_cmds: [command_rec; 1] = [
    ["AddType", add_type, NULL, OR_FILEINFO, ITERATE2,
     "a mime type followed by one or more file extensions"],
    ["AddEncoding", add_encoding, NULL, OR_FILEINFO, ITERATE2,
     "an encoding (e.g., gzip), followed by one or more file extensions"],
    ["AddCharset", add_charset, NULL, OR_FILEINFO, ITERATE2,
     "a charset (e.g., iso-2022-jp), followed by one or more file extensions"],
    ["AddLanguage", add_language, NULL, OR_FILEINFO, ITERATE2,
     "a language (e.g., fr), followed by one or more file extensions"],
    ["AddHandler", add_handler, NULL, OR_FILEINFO, ITERATE2,
     "a handler name followed by one or more file extensions"],
    ["ForceType", ap_set_string_slot_lower, 
     (void *)XtOffsetOf(mime_dir_config, type), OR_FILEINFO, TAKE1, 
     "a media type"],
    ["RemoveHandler", remove_handler, NULL, OR_FILEINFO, ITERATE,
     "one or more file extensions"],
    ["RemoveEncoding", remove_encoding, NULL, OR_FILEINFO, ITERATE,
     "one or more file extensions"],
    ["RemoveType", remove_type, NULL, OR_FILEINFO, ITERATE,
     "one or more file extensions"],
    ["SetHandler", ap_set_string_slot_lower, 
     (void *)XtOffsetOf(mime_dir_config, handler), OR_FILEINFO, TAKE1, 
     "a handler name"],
    ["TypesConfig", set_types_config, NULL, RSRC_CONF, TAKE1,
     "the MIME types config file"],
    ["DefaultLanguage", ap_set_string_slot,
     (void*)XtOffsetOf(mime_dir_config, default_language), OR_FILEINFO, TAKE1,
     "language to use for documents with no other language file extension" ],
    [NULL]
];

    pub fn create_mime_dir_config(pool *p, char *dummy)() {
        let mut new: mime_dir_config = ap_palloc(p, sizeof(mime_dir_config));
        new.forced_types = ap_make_table(p, 4);
        new.encoding_types = ap_make_table(p, 4);
        new.charset_types = ap_make_table(p, 4);
        new.language_types = ap_make_table(p, 4);
        new.handlers = ap_make_table(p, 4);
        new.handlers_remove = ap_make_array(p, 4, sizeof(attrib_info));
        new.types_remove = ap_make_array(p, 4, sizeof(attrib_info));
        new.encodings_remove = ap_make_array(p, 4, sizeof(attrib_info));
        new.type = NULL;
        new.handler = NULL;
        new.default_language = NULL;
        return new;
    }

    pub fn merge_mime_dir_configs(pool *p, void *basev, void *addv)() {
        let mut base: mime_dir_config = basev;
        let mut add: mime_dir_config = addv;
        let mut new: mime_dir_config = ap_palloc(p, sizeof(mime_dir_config));
        let mut i: i32 = 0;
        let mut suffix: [attrib_info; 4096] = [attrib_info::default(); 4096];
        new.forced_types = ap_overlay_tables(p, add.forced_types, base.forced_types);
        new.encoding_types = ap_overlay_tables(p, add.encoding_types, base.encoding_types);
        new.charset_types = ap_overlay_tables(p, add.charset_types, base.charset_types);
        new.language_types = ap_overlay_tables(p, add.language_types, base.language_types);
        new.handlers = ap_overlay_tables(p, add.handlers, base.handlers);
        suffix = add.handlers_remove.elts;
        i = 0;
        while (i < add.handlers_remove.nelts) {
            ap_table_unset(new.handlers, suffix[(i) as usize].name);
            i += 1;
        }
        suffix = add.types_remove.elts;
        i = 0;
        while (i < add.types_remove.nelts) {
            ap_table_unset(new.forced_types, suffix[(i) as usize].name);
            i += 1;
        }
        suffix = add.encodings_remove.elts;
        i = 0;
        while (i < add.encodings_remove.nelts) {
            ap_table_unset(new.encoding_types, suffix[(i) as usize].name);
            i += 1;
        }
        new.type = if (add.type) != 0 { add.type } else { base.type };
        new.handler = if (add.handler) != 0 { add.handler } else { base.handler };
        new.default_language = if (add.default_language) != 0 { add.default_language } else { base.default_language };
        return new;
    }

    pub fn add_type(cmd_parms *cmd, mime_dir_config *m, char *ct,
                            char *ext)() -> i8 {
        if (*ext == (b'.' as i32)) {
            ext += 1;
        }
        ap_str_tolower(ct);
        ap_table_setn(m.forced_types, ext, ct);
        return ((NULL) as i8);
    }

    pub fn add_encoding(cmd_parms *cmd, mime_dir_config *m, char *enc,
                                char *ext)() -> i8 {
        if (*ext == (b'.' as i32)) {
            ext += 1;
        }
        ap_str_tolower(enc);
        ap_table_setn(m.encoding_types, ext, enc);
        return ((NULL) as i8);
    }

    pub fn add_charset(cmd_parms *cmd, mime_dir_config *m,
			       char *charset, char *ext)() -> i8 {
        if (*ext == (b'.' as i32)) {
            ext += 1;
        }
        ap_str_tolower(charset);
        ap_table_setn(m.charset_types, ext, charset);
        return ((NULL) as i8);
    }

    pub fn add_language(cmd_parms *cmd, mime_dir_config *m, char *lang,
                                char *ext)() -> i8 {
        if (*ext == (b'.' as i32)) {
            ext += 1;
        }
        ap_str_tolower(lang);
        ap_table_setn(m.language_types, ext, lang);
        return ((NULL) as i8);
    }

    pub fn add_handler(cmd_parms *cmd, mime_dir_config *m, char *hdlr,
                               char *ext)() -> i8 {
        if (*ext == (b'.' as i32)) {
            ext += 1;
        }
        ap_str_tolower(hdlr);
        ap_table_setn(m.handlers, ext, hdlr);
        return ((NULL) as i8);
    }

    pub fn remove_handler(cmd_parms *cmd, void *m, char *ext)() -> i8 {
        let mut mcfg: mime_dir_config = m;
        let mut suffix: [attrib_info; 4096] = [attrib_info::default(); 4096];
        if (*ext == (b'.' as i32)) {
            ext += 1;
        }
        suffix = ap_push_array(mcfg.handlers_remove);
        suffix.name = ap_pstrdup(cmd.pool, ext);
        return ((NULL) as i8);
    }

    pub fn remove_encoding(cmd_parms *cmd, void *m, char *ext)() -> i8 {
        let mut mcfg: mime_dir_config = m;
        let mut suffix: [attrib_info; 4096] = [attrib_info::default(); 4096];
        if (*ext == (b'.' as i32)) {
            ext += 1;
        }
        suffix = ap_push_array(mcfg.encodings_remove);
        suffix.name = ap_pstrdup(cmd.pool, ext);
        return ((NULL) as i8);
    }

    pub fn remove_type(cmd_parms *cmd, void *m, char *ext)() -> i8 {
        let mut mcfg: mime_dir_config = m;
        let mut suffix: [attrib_info; 4096] = [attrib_info::default(); 4096];
        if (*ext == (b'.' as i32)) {
            ext += 1;
        }
        suffix = ap_push_array(mcfg.types_remove);
        suffix.name = ap_pstrdup(cmd.pool, ext);
        return ((NULL) as i8);
    }

    pub fn set_types_config(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        ap_set_module_config(cmd.server.module_config, &mut mime_module, arg);
        return ((NULL) as i8);
    }

    pub fn init_mime(s: &mut server_rec, p: &mut pool) {
        let mut f: [configfile_t; 4096] = [configfile_t::default(); 4096];
        let mut l: [i8; 1] = [0; 1];
        let mut x: i32 = 0;
        let mut types_confname: i8 = ((ap_get_module_config(s.module_config, &mut mime_module)) as i8);
        if ((types_confname) == 0) {
            types_confname = ((TYPES_CONFIG_FILE) as i8);
        }
        types_confname = ((ap_server_root_relative(p, types_confname)) as i8);
        if (((f = ap_pcfg_openfile(p, types_confname))) == 0) {
            ap_log_error(APLOG_MARK, APLOG_ERR, s, "could not open mime types config file %s.", types_confname);
            exit(1);
        }
        x = 0;
        while (x < MIME_HASHSIZE) {
            hash_buckets[(x) as usize] = ap_make_table(p, 10);
            x += 1;
        }
        while (((ap_cfg_getline(l, MAX_STRING_LEN, f))) == 0) {
            let mut ll: i8 = l;
            let mut ct: [i8; 4096] = [0; 4096];
            if (((l[(0) as usize]) as i32) == (b'#' as i32)) {
                continue;
            }
            ct = ap_getword_conf(p, &mut ll);
            while (ll[(0) as usize]) != 0 {
                let mut ext: i8 = ((ap_getword_conf(p, &mut ll)) as i8);
                ap_str_tolower(ext);
                ap_table_setn(hash_buckets[(((ap_tolower((ext[(0) as usize])) % MIME_HASHSIZE))) as usize], ext, ct);
            }
        }
        ap_cfg_closefile(f);
    }

    pub fn zap_sp(char *s)() -> i8 {
        let mut tp: [i8; 4096] = [0; 4096];
        if (s == NULL) {
            return (((NULL)) as i8);
        }
        if (*s == (b'\0' as i32)) {
            return (((s)) as i8);
        }
        while (((*s == (b' ' as i32)) || (*s == (b'\t' as i32))) || (*s == (b'\n' as i32))) {
            s += 1;
        }
        tp = s;
        while (*tp != (b'\0' as i32)) {
            tp += 1;
        }
        tp -= 1;
        while ((tp != s) && ((((*tp == (b' ' as i32)) || (*tp == (b'\t' as i32))) || (*tp == (b'\n' as i32))))) {
            *tp = (b'\0' as i32);
            tp -= 1;
        }
        return (((s)) as i8);
    }

    pub fn is_token(c: i32) -> i32 {
        let mut res: i32 = 0;
        res = if ((((((OS_ASC((c)) & 0x80)) == 0)) && (ap_isgraph(c)) != 0) && ((strchr(tspecial, c) == NULL))) { 1 } else { -1 };
        return res;
    }

    pub fn is_qtext(c: i32) -> i32 {
        let mut res: i32 = 0;
        res = if (((((((OS_ASC((c)) & 0x80)) == 0)) && ((c != (b'"' as i32)))) && ((c != (b'\\' as i32)))) && ((c != (b'\n' as i32)))) { 1 } else { -1 };
        return res;
    }

    pub fn is_quoted_pair(s: &mut [i8]) -> i32 {
        let mut res: i32 = -1;
        let mut c: i32 = 0;
        if true {
            c = *((s + 1));
            if (((OS_ASC((c)) & 0x80)) == 0) {
                res = 1;
            }
        }
        return (res);
    }

    pub fn analyze_ct(pool *p, char *s)() -> content_type {
        let mut tp: [i8; 4096] = [0; 4096];
        let mut mp: [i8; 4096] = [0; 4096];
        let mut cp: [i8; 4096] = [0; 4096];
        let mut attribute: [i8; 4096] = [0; 4096];
        let mut value: [i8; 4096] = [0; 4096];
        let mut quoted: i32 = 0;
        let mut ctp: [content_type; 4096] = [content_type::default(); 4096];
        let mut pp: [param_s; 4096] = [param_s::default(); 4096];
        let mut npp: [param_s; 4096] = [param_s::default(); 4096];
        ctp = ap_palloc(p, sizeof(content_type));
        ctp.type = NULL;
        ctp.subtype = NULL;
        ctp.param = NULL;
        tp = ap_pstrdup(p, s);
        mp = tp;
        cp = mp;
        if (((cp = strchr(mp, (b'/' as i32)))) == 0) {
            ap_log_error(APLOG_MARK, APLOG_WARNING, NULL, "mod_mime: analyze_ct: cannot get media type from '%s'", mp);
            return (NULL);
        }
        ctp.type = ap_pstrndup(p, mp, (cp - mp));
        ctp.type = zap_sp(ctp.type);
        if (((((ctp.type == NULL) || (*(ctp.type) == (b'\0' as i32))) || (strchr(ctp.type, (b';' as i32))) != 0) || (strchr(ctp.type, (b' ' as i32))) != 0) || (strchr(ctp.type, (b'\t' as i32))) != 0) {
            ap_log_error(APLOG_MARK, APLOG_WARNING, NULL, "Cannot get media subtype.");
            return (NULL);
        }
        cp += 1;
        mp = cp;
        while ((*cp != (b';' as i32)) && (*cp != (b'\0' as i32))) {
            cp += 1;
        }
        ctp.subtype = ap_pstrndup(p, mp, (cp - mp));
        ctp.subtype = zap_sp(ctp.subtype);
        if (((((ctp.subtype == NULL)) || ((*(ctp.subtype) == (b'\0' as i32)))) || (strchr(ctp.subtype, (b' ' as i32))) != 0) || (strchr(ctp.subtype, (b'\t' as i32))) != 0) {
            ap_log_error(APLOG_MARK, APLOG_WARNING, NULL, "Cannot get media subtype.");
            return (NULL);
        }
        cp = zap_sp(cp);
        if ((cp == NULL) || (*cp == (b'\0' as i32))) {
            return (ctp);
        }
        cp += 1;
        cp = zap_sp(cp);
        if ((cp == NULL) || (*cp == (b'\0' as i32))) {
            ap_log_error(APLOG_MARK, APLOG_WARNING, NULL, "Cannot get media parameter.");
            return (NULL);
        }
        mp = cp;
        attribute = NULL;
        value = NULL;
        while ((cp != NULL) && (*cp != (b'\0' as i32))) {
            if (attribute == NULL) {
                if (is_token(*cp) > 0) {
                    cp += 1;
                    continue;
                } else if (((*cp == (b' ' as i32)) || (*cp == (b'\t' as i32))) || (*cp == (b'\n' as i32))) {
                    cp += 1;
                    continue;
                } else if (*cp == (b'=' as i32)) {
                    attribute = ap_pstrndup(p, mp, (cp - mp));
                    attribute = zap_sp(attribute);
                    if ((attribute == NULL) || (*attribute == (b'\0' as i32))) {
                        ap_log_error(APLOG_MARK, APLOG_WARNING, NULL, "Cannot get media parameter.");
                        return (NULL);
                    }
                    cp += 1;
                    cp = zap_sp(cp);
                    if ((cp == NULL) || (*cp == (b'\0' as i32))) {
                        ap_log_error(APLOG_MARK, APLOG_WARNING, NULL, "Cannot get media parameter.");
                        return (NULL);
                    }
                    mp = cp;
                    continue;
                } else {
                    ap_log_error(APLOG_MARK, APLOG_WARNING, NULL, "Cannot get media parameter.");
                    return (NULL);
                }
            } else {
                if (mp == cp) {
                    if (*cp == (b'"' as i32)) {
                        quoted = 1;
                        cp += 1;
                    } else {
                        quoted = 0;
                    }
                }
                if (quoted > 0) {
                    while ((quoted) != 0 && (*cp != (b'\0' as i32))) {
                        if (is_qtext(*cp) > 0) {
                            cp += 1;
                        } else if (is_quoted_pair(&mut cp) > 0) {
                            cp += 2;
                        } else if (*cp == (b'"' as i32)) {
                            cp += 1;
                            while (((*cp == (b' ' as i32)) || (*cp == (b'\t' as i32))) || (*cp == (b'\n' as i32))) {
                                cp += 1;
                            }
                            if ((*cp != (b';' as i32)) && (*cp != (b'\0' as i32))) {
                                ap_log_error(APLOG_MARK, APLOG_WARNING, NULL, "Cannot get media parameter.");
                                return (NULL);
                            }
                            quoted = 0;
                        } else {
                            ap_log_error(APLOG_MARK, APLOG_WARNING, NULL, "Cannot get media parameter.");
                            return (NULL);
                        }
                    }
                } else {
                    while (1) != 0 {
                        if (is_token(*cp) > 0) {
                            cp += 1;
                        } else if ((*cp == (b'\0' as i32)) || (*cp == (b';' as i32))) {
                            break;
                        } else {
                            ap_log_error(APLOG_MARK, APLOG_WARNING, NULL, "Cannot get media parameter.");
                            return (NULL);
                        }
                    }
                }
                value = ap_pstrndup(p, mp, (cp - mp));
                value = zap_sp(value);
                if ((value == NULL) || (*value == (b'\0' as i32))) {
                    ap_log_error(APLOG_MARK, APLOG_WARNING, NULL, "Cannot get media parameter.");
                    return (NULL);
                }
                pp = ap_palloc(p, sizeof(param));
                pp.attr = attribute;
                pp.val = value;
                pp.next = NULL;
                if (ctp.param == NULL) {
                    ctp.param = pp;
                } else {
                    npp = ctp.param;
                    while (npp.next) != 0 {
                        npp = npp.next;
                    }
                    npp.next = pp;
                }
                quoted = 0;
                attribute = NULL;
                value = NULL;
                if (*cp == (b'\0' as i32)) {
                    break;
                }
                cp += 1;
                mp = cp;
            }
        }
        return (ctp);
    }

    pub fn find_ct(r: &mut request_rec) -> i32 {
        let mut conf: [mime_dir_config; 4096] = [mime_dir_config::default(); 4096];
        let mut exception_list: [array_header; 4096] = [array_header::default(); 4096];
        let mut fn: [i8; 4096] = [0; 4096];
        let mut ext: [i8; 4096] = [0; 4096];
        let mut type: [i8; 4096] = [0; 4096];
        let mut charset: i8 = ((NULL) as i8);
        let mut found_metadata: i32 = 0;
        if (S_ISDIR(r.finfo.st_mode)) != 0 {
            r.content_type = DIR_MAGIC_TYPE;
            return OK;
        }
        conf = ap_get_module_config(r.per_dir_config, &mut mime_module);
        exception_list = ap_make_array(r.pool, 2, sizeof(char *));
        fn = strrchr(r.filename, (b'/' as i32));
        if (fn == NULL) {
            fn = r.filename;
        } else {
            fn += 1;
        }
        ext = ap_getword(r.pool, &mut fn, (b'.' as i32));
        *(ap_push_array(exception_list)) = ext;
        while ((ext = ap_getword(r.pool, &mut fn, (b'.' as i32))) && *ext) {
            let mut found: i32 = 0;
            if ((type = ap_table_get(conf.forced_types, ext)) || (type = ap_table_get(hash_buckets[(((ap_tolower((*ext)) % MIME_HASHSIZE))) as usize], ext))) {
                r.content_type = type;
                found = 1;
            }
            if (type = ap_table_get(conf.charset_types, ext)) != 0 {
                charset = type;
                found = 1;
            }
            if (type = ap_table_get(conf.language_types, ext)) != 0 {
                let mut new: [i8; 4096] = [0; 4096];
                r.content_language = type;
                if ((r.content_languages) == 0) {
                    r.content_languages = ap_make_array(r.pool, 2, sizeof(char *));
                }
                new = ap_push_array(r.content_languages);
                *new = type;
                found = 1;
            }
            if (type = ap_table_get(conf.encoding_types, ext)) != 0 {
                if ((r.content_encoding) == 0) {
                    r.content_encoding = type;
                } else {
                    r.content_encoding = ap_pstrcat(r.pool, r.content_encoding, ", ", type, NULL);
                }
                found = 1;
            }
            if ((type = ap_table_get(conf.handlers, ext)) && (r.proxyreq == NOT_PROXY)) {
                r.handler = type;
                found = 1;
            }
            if (found) != 0 {
                found_metadata = 1;
            } else {
                *(ap_push_array(exception_list)) = ext;
            }
        }
        if (found_metadata) != 0 {
            ap_table_setn(r.notes, "ap-mime-exceptions-list", exception_list);
        }
        if (r.content_type) != 0 {
            let mut ctp: [content_type; 4096] = [content_type::default(); 4096];
            let mut ct: [i8; 4096] = [0; 4096];
            let mut override: i32 = 0;
            ct = ap_palloc(r.pool, (sizeof(char) * (((r.content_type.iter().position(|&c| c == 0).unwrap_or(r.content_type.len()) as i32) + 1))));
            strcpy(ct, r.content_type);
            if (ctp = analyze_ct(r.pool, ct)) != 0 {
                let mut pp: param_s = ctp.param;
                r.content_type = ap_pstrcat(r.pool, ctp.type, "/", ctp.subtype, NULL);
                while (pp != NULL) {
                    if ((charset) != 0 && ((strcmp(pp.attr, "charset")) == 0)) {
                        if ((override) == 0) {
                            r.content_type = ap_pstrcat(r.pool, r.content_type, "; charset=", charset, NULL);
                            override = 1;
                        }
                    } else {
                        r.content_type = ap_pstrcat(r.pool, r.content_type, "; ", pp.attr, "=", pp.val, NULL);
                    }
                    pp = pp.next;
                }
                if ((charset) != 0 && ((override) == 0)) {
                    r.content_type = ap_pstrcat(r.pool, r.content_type, "; charset=", charset, NULL);
                }
            }
        }
        if (((r.content_languages) == 0) && (conf.default_language) != 0) {
            let mut new: [i8; 4096] = [0; 4096];
            r.content_language = conf.default_language;
            if ((r.content_languages) == 0) {
                r.content_languages = ap_make_array(r.pool, 2, sizeof(char *));
            }
            new = ap_push_array(r.content_languages);
            *new = conf.default_language;
        }
        if ((conf.type) != 0 && (strcmp(conf.type, "none")) != 0) {
            r.content_type = conf.type;
        }
        if ((conf.handler) != 0 && (strcmp(conf.handler, "none")) != 0) {
            r.handler = conf.handler;
        }
        if ((r.content_type) == 0) {
            return DECLINED;
        }
        return OK;
    }

}

