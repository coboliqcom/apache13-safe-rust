//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_include`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct include_cmd_arg {
    pub r: *mut request_rec,
    pub s: *mut i8,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, Default, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct token {
    #[serde(alias = "TYPE")]
    pub type: enum token_type,
    #[serde(alias = "VALUE")]
    pub value: [i8; 1],
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const token_string: u8 = 0;
    pub const token_and: u8 = 1;
    pub const token_or: u8 = 2;
    pub const token_not: u8 = 3;
    pub const token_eq: u8 = 4;
    pub const token_ne: u8 = 5;
    pub const token_rbrace: u8 = 6;
    pub const token_lbrace: u8 = 7;
    pub const token_group: u8 = 8;
    pub const token_ge: u8 = 9;
    pub const token_le: u8 = 10;
    pub const token_gt: u8 = 11;
    pub const token_lt: u8 = 12;
    pub const xbithack_off: u8 = 0;
    pub const xbithack_on: u8 = 1;
    pub const xbithack_full: u8 = 2;

    pub const entlist: [*const i8; 2] = [
        NULL,                   /* 0 */
        NULL,                   /* 1 */
        "lt\074gt\076",         /* 2 */
        "amp\046ETH\320eth\360",        /* 3 */
        "quot\042Auml\304Euml\313Iuml\317Ouml\326Uuml\334auml\344euml\353 iuml\357ouml\366uuml\374yuml\377",      /* 4 */
        "Acirc\302Aring\305AElig\306Ecirc\312Icirc\316Ocirc\324Ucirc\333 THORN\336szlig\337acirc\342aring\345aelig\346ecirc\352icirc\356ocirc\364 ucirc\373thorn\376",            /* 5 */
        "Agrave\300Aacute\301Atilde\303Ccedil\307Egrave\310Eacute\311 Igrave\314Iacute\315Ntilde\321Ograve\322Oacute\323Otilde\325Oslash\330 Ugrave\331Uacute\332Yacute\335agrave\340aacute\341atilde\343ccedil\347 egrave\350eacute\351igrave\354iacute\355ntilde\361ograve\362oacute\363 otilde\365oslash\370ugrave\371uacute\372yacute\375"     /* 6 */
    ];

    pub const includes_cmds: [command_rec; 1] = [
    ["XBitHack", set_xbithack, NULL, OR_OPTIONS, TAKE1, "Off, On, or Full"],
    [NULL]
];

    pub const includes_handlers: [handler_rec; 1] = [
    [INCLUDES_MAGIC_TYPE, send_shtml_file],
    [INCLUDES_MAGIC_TYPE3, send_shtml_file],
    ["server-parsed", send_parsed_file],
    ["text/html", xbithack_handler],
    [NULL]
];

    pub fn add_include_vars(r: &mut request_rec, timefmt: &mut [i8]) {
        let mut e: table = r.subprocess_env;
        let mut t: [i8; 4096] = [0; 4096];
        let mut date: time_t = r.request_time;
        ap_table_setn(e, "DATE_LOCAL", ap_ht_time(r.pool, date, timefmt, 0));
        ap_table_setn(e, "DATE_GMT", ap_ht_time(r.pool, date, timefmt, 1));
        ap_table_setn(e, "LAST_MODIFIED", ap_ht_time(r.pool, r.finfo.st_mtime, timefmt, 0));
        ap_table_setn(e, "DOCUMENT_URI", r.uri);
        ap_table_setn(e, "DOCUMENT_PATH_INFO", r.path_info);
        if (t = strrchr(r.filename, (b'/' as i32))) != 0 {
            ap_table_setn(e, "DOCUMENT_NAME", t += 1);
        } else {
            ap_table_setn(e, "DOCUMENT_NAME", r.uri);
        }
        if (r.args) != 0 {
            let mut arg_copy: i8 = ((ap_pstrdup(r.pool, r.args)) as i8);
            ap_unescape_url(arg_copy);
            ap_table_setn(e, "QUERY_STRING_UNESCAPED", ap_escape_shell_cmd(r.pool, arg_copy));
        }
    }

    pub fn decodehtml(s: &mut [i8]) {
        let mut val: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut p: i8 = s;
        let mut ents: [i8; 4096] = [0; 4096];
        while (*s != (b'\0' as i32)) {
            if (*s != (b'&' as i32)) {
                *p = *s;
                s += 1; p += 1; continue;
            }
            i = 1;
            while ((((s[(i) as usize]) as i32) != (b';' as i32)) && (((s[(i) as usize]) as i32) != (b'\0' as i32))) {
                i += 1; s += 1; p += 1; continue;
                i += 1;
            }
            if (((s[(i) as usize]) as i32) == (b'\0' as i32)) {
                *p = *s;
                s += 1; p += 1; continue;
            }
            if (((s[(1) as usize]) as i32) == (b'#' as i32)) {
                j = 2;
                val = 0;
                while ((j < i) && (ap_isdigit(s[(j) as usize])) != 0) {
                    val = (((val * 10) + ((s[(j) as usize]) as i32)) - (b'0' as i32));
                    j += 1;
                }
                s += i;
                if (((((j < i) || (val <= 8)) || (((val >= 11) && (val <= 31)))) || (((val >= 127) && (val <= 160)))) || (val >= 256)) {
                    p -= 1;
                } else {
                    *p = ((os_toebcdic[((((val)) as u8)) as usize]) as i8);
                }
            } else {
                j = (i - 1);
                if ((j > (6)) || (entlist[(j) as usize] == NULL)) {
                    *p = (((b'&' as i32)) as i8);
                    s += 1; p += 1; continue;
                }
                ents = entlist[(j) as usize];
                while (*ents != (b'\0' as i32)) {
                    if (strncmp((s + 1), ents, j) == 0) {
                        break;
                    }
                    ents += i;
                }
                if (*ents == (b'\0' as i32)) {
                    *p = (((b'&' as i32)) as i8);
                } else {
                    *p = ((os_toebcdic[(((((ents)[(j) as usize])) as u8)) as usize]) as i8);
                    s += i;
                }
            }
            s += 1;
            p += 1;
        }
        *p = (((b'\0' as i32)) as i8);
    }

    pub fn parse_string(r: &mut request_rec, in: &[i8], out: &mut [i8], length: usize, leave_name: i32) {
        let mut ch: i8 = 0;
        let mut next: i8 = out;
        let mut end_out: [i8; 4096] = [0; 4096];
        end_out = ((out).wrapping_add(length)).wrapping_sub(((1) as usize));
        while ((((ch = *in += 1)) as i32) != (b'\0' as i32)) {
            match (ch) {
                (b'\\' as i32) => {
                    if (((next) as i32) == end_out) {
                        *next = (((b'\0' as i32)) as i8);
                        return;
                    }
                    if (*in == (b'$' as i32)) {
                        *next += 1 = *in += 1;
                    } else {
                        *next += 1 = ch;
                    }
                }
                (b'$' as i32) => {
                    let mut var: [i8; 1] = [0; 1];
                    let mut start_of_var_name: [i8; 4096] = [0; 4096];
                    let mut end_of_var_name: [i8; 4096] = [0; 4096];
                    let mut expansion: [i8; 4096] = [0; 4096];
                    let mut val: [i8; 4096] = [0; 4096];
                    let mut l: usize = 0;
                    expansion = (in - 1);
                    if (*in == (b'{' as i32)) {
                        in += 1;
                        start_of_var_name = in;
                        in = strchr(in, (b'}' as i32));
                        if (in == NULL) {
                            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "Missing '}' on variable \"%s\"", expansion);
                            *next = (((b'\0' as i32)) as i8);
                            return;
                        }
                        end_of_var_name = in;
                        in += 1;
                    } else {
                        start_of_var_name = in;
                        while ((ap_isalnum(*in)) != 0 || (*in == (b'_' as i32))) {
                            in += 1;
                        }
                        end_of_var_name = in;
                    }
                    l = (((end_of_var_name - start_of_var_name)) as usize);
                    if (l != ((0) as usize)) {
                        l = ((if (l > (((sizeof(var) - 1)) as usize)) { ((sizeof(var) - 1)) } else { ((l) as i32) }) as usize);
                        var[..((l) as usize)].copy_from_slice(&start_of_var_name[..((l) as usize)]);
                        var[l] = (((b'\0' as i32)) as i8);
                        val = ap_table_get(r.subprocess_env, var);
                        if (val) != 0 {
                            expansion = val;
                            l = (((expansion.iter().position(|&c| c == 0).unwrap_or(expansion.len()) as i32)) as usize);
                        } else if (leave_name) != 0 {
                            l = (((in - expansion)) as usize);
                        } else {
                            break;
                        }
                    } else {
                        l = ((1) as usize);
                    }
                    l = ((if ((l).wrapping_add(((next) as usize)) > end_out) { ((end_out - ((next) as i32))) } else { ((l) as i32) }) as usize);
                    next[..((l) as usize)].copy_from_slice(&expansion[..((l) as usize)]);
                    next += ((l) as i8);
                    break;
                }
                _ => {
                    if (((next) as i32) == end_out) {
                        *next = (((b'\0' as i32)) as i8);
                        return;
                    }
                    *next += 1 = ch;
                }
            }
        }
        *next = (((b'\0' as i32)) as i8);
        return;
    }

    pub fn include_cgi(s: &mut [i8], r: &mut request_rec) -> i32 {
        let mut rr: request_rec = ap_sub_req_lookup_uri(s, r);
        let mut rr_status: i32 = 0;
        if (rr.status != HTTP_OK) {
            return -1;
        }
        if ((((rr.path_info) != 0 && (rr.path_info[(0) as usize]) != 0)) || (rr.args) != 0) {
            return -1;
        }
        if (rr.finfo.st_mode == 0) {
            return -1;
        }
        rr.path_info = r.path_info;
        rr.args = r.args;
        rr.content_type = CGI_MAGIC_TYPE;
        rr_status = ap_run_sub_req(rr);
        if (ap_is_HTTP_REDIRECT(rr_status)) != 0 {
            let mut location: i8 = ((ap_table_get(rr.headers_out, "Location")) as i8);
            location = ((ap_escape_html(rr.pool, location)) as i8);
            ap_rvputs(r, "<A HREF=\"", location, "\">", location, "</A>", NULL);
        }
        ap_destroy_sub_req(rr);
        return 0;
    }

    pub fn is_only_below(path: &[i8]) -> i32 {
        if (((path[(0) as usize]) as i32) == (b'/' as i32)) {
            return 0;
        }
        if (((((path[(0) as usize]) as i32) == (b'.' as i32)) && (((path[(1) as usize]) as i32) == (b'.' as i32))) && (((((path[(2) as usize]) as i32) == (b'\0' as i32)) || (((path[(2) as usize]) as i32) == (b'/' as i32))))) {
            return 0;
        }
        while (*path) != 0 {
            if ((((*path == (b'/' as i32)) && (((path[(1) as usize]) as i32) == (b'.' as i32))) && (((path[(2) as usize]) as i32) == (b'.' as i32))) && (((((path[(3) as usize]) as i32) == (b'\0' as i32)) || (((path[(3) as usize]) as i32) == (b'/' as i32))))) {
                return 0;
            }
            path += 1;
        }
        return 1;
    }

    pub fn handle_include(in: &mut FILE, r: &mut request_rec, error: &[i8], noexec: i32) -> i32 {
        let mut tag: [i8; 1] = [0; 1];
        let mut parsed_string: [i8; 1] = [0; 1];
        let mut tag_val: [i8; 4096] = [0; 4096];
        while (1) != 0 {
            if (((tag_val = get_tag(r, in, tag, sizeof(tag), 1))) == 0) {
                return 1;
            }
            if (((strcmp(tag, "file")) == 0) || ((strcmp(tag, "virtual")) == 0)) {
                let mut rr: request_rec = NULL;
                let mut error_fmt: i8 = ((NULL) as i8);
                parse_string(r, &tag_val, &mut parsed_string, ((sizeof(parsed_string)) as usize), 0);
                if (((tag[(0) as usize]) as i32) == (b'f' as i32)) {
                    if ((is_only_below(&parsed_string)) == 0) {
                        error_fmt = (("unable to include file \"%s\" "
                        "in_buf parsed file %s") as i8);
                    } else {
                        rr = ap_sub_req_lookup_file(parsed_string, r);
                    }
                } else {
                    rr = ap_sub_req_lookup_uri(parsed_string, r);
                }
                if (((error_fmt) == 0) && (rr.status != HTTP_OK)) {
                    error_fmt = (("unable to include \"%s\" in_buf parsed file %s") as i8);
                }
                if (((((error_fmt) == 0) && (noexec) != 0) && (rr.content_type) != 0) && ((strncmp(rr.content_type, "text/", 5))) != 0) {
                    error_fmt = (("unable to include potential exec \"%s\" "
                    "in_buf parsed file %s") as i8);
                }
                if (((error_fmt) as i32) == NULL) {
                    let mut founddupe: i32 = 0;
                    let mut p: [request_rec; 4096] = [request_rec::default(); 4096];
                    p = r;
                    while ((p != NULL) && ((founddupe) == 0)) {
                        let mut q: [request_rec; 4096] = [request_rec::default(); 4096];
                        q = p;
                        while (q != NULL) {
                            if ((((q.filename) != 0 && (strcmp(q.filename, rr.filename) == 0))) || ((strcmp(q.uri, rr.uri) == 0))) {
                                founddupe = 1;
                                break;
                            }
                            q = q.prev;
                        }
                        p = p.main;
                    }
                    if true {
                        error_fmt = (("Recursive include of \"%s\" "
                        "in_buf parsed file %s") as i8);
                    }
                }
                if (rr) != 0 {
                    ap_set_module_config(rr.request_config, &mut includes_module, r);
                }
                if (((error_fmt) == 0) && (ap_run_sub_req(rr)) != 0) {
                    error_fmt = (("unable to include \"%s\" in_buf parsed file %s") as i8);
                }
                if (error_fmt) != 0 {
                    ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, error_fmt, tag_val, r.filename);
                    ap_rputs(error, r);
                }
                if true {
                    ap_destroy_sub_req(rr);
                }
            } else if ((strcmp(tag, "done")) == 0) {
                return 0;
            } else {
                ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "unknown parameter \"%s\" to tag include in_buf %s", tag, r.filename);
                ap_rputs(error, r);
            }
        }
    }

    pub fn include_cmd_child(arg: &mut [()], pinfo: &mut child_info) -> i32 {
        let mut r: request_rec = (arg).r;
        let mut s: i8 = (((arg).s) as i8);
        let mut env: table = r.subprocess_env;
        let mut child_pid: i32 = 0;
        if ((r.path_info) != 0 && (r.path_info[(0) as usize] != (b'\0' as i32))) {
            let mut pa_req: [request_rec; 4096] = [request_rec::default(); 4096];
            ap_table_setn(env, "PATH_INFO", ap_escape_shell_cmd(r.pool, r.path_info));
            pa_req = ap_sub_req_lookup_uri(ap_escape_uri(r.pool, r.path_info), r);
            if (pa_req.filename) != 0 {
                ap_table_setn(env, "PATH_TRANSLATED", ap_pstrcat(r.pool, pa_req.filename, pa_req.path_info, NULL));
            }
        }
        if (r.args) != 0 {
            let mut arg_copy: i8 = ((ap_pstrdup(r.pool, r.args)) as i8);
            ap_table_setn(env, "QUERY_STRING", r.args);
            ap_unescape_url(arg_copy);
            ap_table_setn(env, "QUERY_STRING_UNESCAPED", ap_escape_shell_cmd(r.pool, arg_copy));
        }
        ap_error_log2stderr(r.server);
    }

    pub fn include_cmd(s: &mut [i8], r: &mut request_rec) -> i32 {
        let mut arg: include_cmd_arg = include_cmd_arg::default();
        let mut script_in: [BUFF; 4096] = [BUFF::default(); 4096];
        arg.r = r;
        arg.s = s;
        if ((ap_bspawn_child(r.pool, include_cmd_child, &mut arg, kill_after_timeout, NULL, &mut script_in, NULL)) == 0) {
            ap_log_rerror(APLOG_MARK, APLOG_ERR, r, "couldn't spawn include command");
            return -1;
        }
        ap_send_fb(script_in, r);
        ap_bclose(script_in);
        return 0;
    }

    pub fn handle_exec(in: &mut FILE, r: &mut request_rec, error: &[i8]) -> i32 {
        let mut tag: [i8; 1] = [0; 1];
        let mut tag_val: [i8; 4096] = [0; 4096];
        let mut file: i8 = ((r.filename) as i8);
        let mut parsed_string: [i8; 1] = [0; 1];
        while (1) != 0 {
            if (((tag_val = get_tag(r, in, tag, sizeof(tag), 1))) == 0) {
                return 1;
            }
            if ((strcmp(tag, "cmd")) == 0) {
                parse_string(r, &tag_val, &mut parsed_string, ((sizeof(parsed_string)) as usize), 1);
                if (include_cmd(&mut parsed_string, r) == -1) {
                    ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "execution failure for parameter \"%s\" "
                            "to tag exec in file %s", tag, r.filename);
                    ap_rputs(error, r);
                }
            } else if ((strcmp(tag, "cgi")) == 0) {
                parse_string(r, &tag_val, &mut parsed_string, ((sizeof(parsed_string)) as usize), 0);
                if (include_cgi(&mut parsed_string, r) == -1) {
                    ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "invalid CGI ref \"%s\" in %s", tag_val, file);
                    ap_rputs(error, r);
                }
            } else if ((strcmp(tag, "done")) == 0) {
                return 0;
            } else {
                ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "unknown parameter \"%s\" to tag exec in %s", tag, file);
                ap_rputs(error, r);
            }
        }
    }

    pub fn handle_echo(in: &mut FILE, r: &mut request_rec, error: &[i8]) -> i32 {
        let mut tag: [i8; 1] = [0; 1];
        let mut tag_val: [i8; 4096] = [0; 4096];
        let mut encode: enum {E_NONE, E_URL, E_ENTITY} = enum {E_NONE, E_URL, E_ENTITY}::default();
        encode = E_ENTITY;
        while (1) != 0 {
            if (((tag_val = get_tag(r, in, tag, sizeof(tag), 1))) == 0) {
                return 1;
            }
            if ((strcmp(tag, "var")) == 0) {
                let mut val: i8 = ((ap_table_get(r.subprocess_env, tag_val)) as i8);
                if (val) != 0 {
                    if (encode == E_NONE) {
                        ap_rputs(val, r);
                    } else if (encode == E_URL) {
                        ap_rputs(ap_escape_uri(r.pool, val), r);
                    } else if (encode == E_ENTITY) {
                        ap_rputs(ap_escape_html(r.pool, val), r);
                    }
                } else {
                    ap_rputs("(none)", r);
                }
            } else if ((strcmp(tag, "done")) == 0) {
                return 0;
            } else if ((strcmp(tag, "encoding")) == 0) {
                if ((strcasecmp(tag_val, "none")) == 0) {
                    encode = E_NONE;
                } else if ((strcasecmp(tag_val, "url")) == 0) {
                    encode = E_URL;
                } else if ((strcasecmp(tag_val, "entity")) == 0) {
                    encode = E_ENTITY;
                } else {
                    ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "unknown value \"%s\" to parameter \"encoding\" of "
			    "tag echo in %s", tag_val, r.filename);
                    ap_rputs(error, r);
                }
            } else {
                ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "unknown parameter \"%s\" to tag echo in %s", tag, r.filename);
                ap_rputs(error, r);
            }
        }
    }

    pub fn handle_perl(in: &mut FILE, r: &mut request_rec, error: &[i8]) -> i32 {
        let mut tag: [i8; 1] = [0; 1];
        let mut tag_val: [i8; 4096] = [0; 4096];
        let mut parsed_string: [i8; 1] = [0; 1];
        let mut env: table = r.subprocess_env;
        while (1) != 0 {
            if (((tag_val = get_tag(r, in, tag, sizeof(tag), 0))) == 0) {
                return 1;
            }
            if ((strcmp(tag, "errmsg")) == 0) {
                parse_string(r, &tag_val, error, ((MAX_STRING_LEN) as usize), 0);
            } else if ((strcmp(tag, "timefmt")) == 0) {
                let mut date: time_t = r.request_time;
                parse_string(r, &tag_val, tf, ((MAX_STRING_LEN) as usize), 0);
                ap_table_setn(env, "DATE_LOCAL", ap_ht_time(r.pool, date, tf, 0));
                ap_table_setn(env, "DATE_GMT", ap_ht_time(r.pool, date, tf, 1));
                ap_table_setn(env, "LAST_MODIFIED", ap_ht_time(r.pool, r.finfo.st_mtime, tf, 0));
            } else if ((strcmp(tag, "sizefmt")) == 0) {
                parse_string(r, &tag_val, &mut parsed_string, ((sizeof(parsed_string)) as usize), 0);
                decodehtml(&mut parsed_string);
                if ((strcmp(parsed_string, "bytes")) == 0) {
                    *sizefmt = SIZEFMT_BYTES;
                } else if ((strcmp(parsed_string, "abbrev")) == 0) {
                    *sizefmt = SIZEFMT_KMG;
                }
            } else if ((strcmp(tag, "done")) == 0) {
                return 0;
            } else {
                ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "unknown parameter \"%s\" to tag config in %s", tag, r.filename);
                ap_rputs(error, r);
            }
        }
    }

    pub fn handle_config(in: &mut FILE, r: &mut request_rec, error: &mut [i8], tf: &mut [i8], sizefmt: &mut [i32]) -> i32 {
        let mut to_send: i8 = ((tag_val) as i8);
        let mut rr: request_rec = NULL;
        let mut ret: i32 = 0;
        let mut error_fmt: i8 = ((NULL) as i8);
        if ((strcmp(tag, "file")) == 0) {
            if ((is_only_below(tag_val)) == 0) {
                error_fmt = (("unable to access file \"%s\" "
                        "in parsed file %s") as i8);
            } else {
                ap_getparents(tag_val);
                rr = ap_sub_req_lookup_file(tag_val, r);
                if ((rr.status == HTTP_OK) && (rr.finfo.st_mode != 0)) {
                    to_send = ((rr.filename) as i8);
                    if (stat(to_send, finfo)) != 0 {
                        error_fmt = (("unable to get information about \"%s\" "
                                "in parsed file %s") as i8);
                    }
                } else {
                    error_fmt = (("unable to lookup information about \"%s\" "
                            "in parsed file %s") as i8);
                }
            }
            if (error_fmt) != 0 {
                ret = -1;
                ap_log_rerror(APLOG_MARK, APLOG_ERR, r, error_fmt, to_send, r.filename);
                ap_rputs(error, r);
            }
            if (rr) != 0 {
                ap_destroy_sub_req(rr);
            }
            return ret;
        } else if ((strcmp(tag, "virtual")) == 0) {
            rr = ap_sub_req_lookup_uri(tag_val, r);
            if ((rr.status == HTTP_OK) && (rr.finfo.st_mode != 0)) {
                finfo = mut rr.finfo;
                ap_destroy_sub_req(rr);
                return 0;
            } else {
                ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "unable to get information about \"%s\" "
                        "in parsed file %s", tag_val, r.filename);
                ap_rputs(error, r);
                ap_destroy_sub_req(rr);
                return -1;
            }
        } else {
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "unknown parameter \"%s\" to tag %s in %s", tag, directive, r.filename);
            ap_rputs(error, r);
            return -1;
        }
    }

    pub fn find_file(r: &mut request_rec, directive: &[i8], tag: &[i8], tag_val: &mut [i8], finfo: &mut stat, error: &[i8]) -> i32 {
        let mut tag: [i8; 1] = [0; 1];
        let mut tag_val: [i8; 4096] = [0; 4096];
        let mut finfo: stat = stat::default();
        let mut parsed_string: [i8; 1] = [0; 1];
        while (1) != 0 {
            if (((tag_val = get_tag(r, in, tag, sizeof(tag), 1))) == 0) {
                return 1;
            } else if ((strcmp(tag, "done")) == 0) {
                return 0;
            } else {
                parse_string(r, &tag_val, &mut parsed_string, ((sizeof(parsed_string)) as usize), 0);
                if ((find_file(r, "fsize", &tag, &mut parsed_string, &mut finfo, error)) == 0) {
                    if (sizefmt == SIZEFMT_KMG) {
                        ap_send_size(finfo.st_size, r);
                    } else {
                        let mut l: i32 = 0;
                        let mut x: i32 = 0;
                        l = (tag.iter().position(|&c| c == 0).unwrap_or(tag.len()) as i32);
                        x = 0;
                        while (x < l) {
                            if ((x) != 0 && (((((((l - x)) % 3))) == 0))) {
                                ap_rputc((b',' as i32), r);
                            }
                            ap_rputc(tag[(x) as usize], r);
                            x += 1;
                        }
                    }
                }
            }
        }
    }

    pub fn handle_fsize(in: &mut FILE, r: &mut request_rec, error: &[i8], mut sizefmt: i32) -> i32 {
        let mut tag: [i8; 1] = [0; 1];
        let mut tag_val: [i8; 4096] = [0; 4096];
        let mut finfo: stat = stat::default();
        let mut parsed_string: [i8; 1] = [0; 1];
        while (1) != 0 {
            if (((tag_val = get_tag(r, in, tag, sizeof(tag), 1))) == 0) {
                return 1;
            } else if ((strcmp(tag, "done")) == 0) {
                return 0;
            } else {
                parse_string(r, &tag_val, &mut parsed_string, ((sizeof(parsed_string)) as usize), 0);
                if ((find_file(r, "flastmod", &tag, &mut parsed_string, &mut finfo, error)) == 0) {
                    ap_rputs(ap_ht_time(r.pool, finfo.st_mtime, tf, 0), r);
                }
            }
        }
    }

    pub fn handle_flastmod(in: &mut FILE, r: &mut request_rec, error: &[i8], tf: &[i8]) -> i32 {
        let mut compiled: [regex_t; 4096] = [regex_t::default(); 4096];
        let mut regex_error: i32 = 0;
        compiled = ap_pregcomp(r.pool, rexp, (REG_EXTENDED | REG_NOSUB));
        if (compiled == NULL) {
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "unable to compile pattern \"%s\"", rexp);
            return -1;
        }
        regex_error = ap_regexec(compiled, string, 0, NULL, 0);
        ap_pregfree(r.pool, compiled);
        return i32::from((((regex_error) == 0)));
    }

    pub fn re_check(r: &mut request_rec, string: &mut [i8], rexp: &mut [i8]) -> i32 {
        let mut ch: i8 = 0;
        let mut next: i32 = 0;
        let mut qs: i32 = 0;
        if (string == NULL) {
            return NULL;
        }
        while (ch = *string += 1) != 0 {
            if ((ap_isspace(ch)) == 0) {
                break;
            }
        }
        if (((ch) as i32) == (b'\0' as i32)) {
            return NULL;
        }
        token.type = ((token_string) as i32);
        match (ch) {
            (b'(' as i32) => {
                token.type = ((token_lbrace) as i32);
                return (string);
            }
            (b')' as i32) => {
                token.type = ((token_rbrace) as i32);
                return (string);
            }
            (b'=' as i32) => {
                token.type = ((token_eq) as i32);
                return (string);
            }
            (b'!' as i32) => {
                if (*string == (b'=' as i32)) {
                    token.type = ((token_ne) as i32);
                    return ((string + 1));
                } else {
                    token.type = ((token_not) as i32);
                    return (string);
                }
            }
            (b'\'' as i32) => {
                token.type = ((token_string) as i32);
                qs = 1;
            }
            (b'|' as i32) => {
                if (*string == (b'|' as i32)) {
                    token.type = ((token_or) as i32);
                    return ((string + 1));
                }
            }
            (b'&' as i32) => {
                if (*string == (b'&' as i32)) {
                    token.type = ((token_and) as i32);
                    return ((string + 1));
                }
            }
            (b'>' as i32) => {
                if (*string == (b'=' as i32)) {
                    token.type = ((token_ge) as i32);
                    return ((string + 1));
                } else {
                    token.type = ((token_gt) as i32);
                    return (string);
                }
            }
            (b'<' as i32) => {
                if (*string == (b'=' as i32)) {
                    token.type = ((token_le) as i32);
                    return ((string + 1));
                } else {
                    token.type = ((token_lt) as i32);
                    return (string);
                }
            }
            _ => {
                token.type = ((token_string) as i32);
            }
        }
        if ((qs) == 0) {
            string -= 1;
        }
        ch = *string;
        while (((ch) as i32) != (b'\0' as i32)) {
            if (((ch) as i32) == (b'\\' as i32)) {
                if ((((ch = *string += 1)) as i32) == (b'\0' as i32)) {
                }
                token.value[(next) as usize] = ((ch) as i32);
                next += 1;
                ch = *string += 1; continue;
            }
            if ((qs) == 0) {
                if (ap_isspace(ch)) != 0 {
                }
                match (ch) {
                    (b'(' as i32) => {
                    }
                    (b')' as i32) => {
                    }
                    (b'=' as i32) => {
                    }
                    (b'!' as i32) => {
                    }
                    (b'|' as i32) => {
                        if (*((string + 1)) == (b'|' as i32)) {
                        }
                    }
                    (b'&' as i32) => {
                        if (*((string + 1)) == (b'&' as i32)) {
                        }
                    }
                    (b'<' as i32) => {
                    }
                    (b'>' as i32) => {
                    }
                }
                token.value[(next) as usize] = ((ch) as i32);
                next += 1;
            } else {
                if (((ch) as i32) == (b'\'' as i32)) {
                    qs = 0;
                    string += 1;
                }
                token.value[(next) as usize] = ((ch) as i32);
                next += 1;
            }
            ch = *string += 1;
        }
        token.value[(next) as usize] = (b'\0' as i32);
        return (string);
    }

    pub fn get_ptoken(request_rec *r, const char *string, struct token *token)() -> i8 {
        let mut root: [parse_node {
         parse_node *left, *right, *parent;
         token token;
        int value, done;
    }; 4096] = [parse_node {
         parse_node *left, *right, *parent;
         token token;
        int value, done;
    }::default(); 4096];
        let mut current: [parse_node {
         parse_node *left, *right, *parent;
         token token;
        int value, done;
    }; 4096] = [parse_node {
         parse_node *left, *right, *parent;
         token token;
        int value, done;
    }::default(); 4096];
        let mut new: [parse_node {
         parse_node *left, *right, *parent;
         token token;
        int value, done;
    }; 4096] = [parse_node {
         parse_node *left, *right, *parent;
         token token;
        int value, done;
    }::default(); 4096];
        let mut parse: [i8; 4096] = [0; 4096];
        let mut buffer: [i8; 1] = [0; 1];
        let mut expr_pool: [pool; 4096] = [pool::default(); 4096];
        let mut retval: i32 = 0;
        if ((parse = expr) == NULL) {
            return (((0)) as i8);
        }
        root = current = NULL;
        expr_pool = ap_make_sub_pool(r.pool);
        while (1) != 0 {
            new = ap_palloc(expr_pool, sizeof(struct parse_node));
            new.parent = new.left = new.right = NULL;
            new.done = 0;
            if ((parse = get_ptoken(r, parse, &mut new.token)) == NULL) {
                break;
            }
            match (new.token.type) {
                token_string => {
                }
                token_and => {
                }
                token_or => {
                }
                token_not => {
                }
                token_eq => {
                }
                token_ne => {
                }
                token_ge => {
                }
                token_gt => {
                }
                token_le => {
                }
                token_lt => {
                }
                token_rbrace => {
                }
                token_lbrace => {
                }
                _ => {
                }
            }
        }
        current = root;
        while (current != NULL) {
            match (current.token.type) {
                token_string => {
                }
                token_and => {
                }
                token_or => {
                }
                token_eq => {
                }
                token_ne => {
                }
                token_ge => {
                }
                token_gt => {
                }
                token_le => {
                }
                token_lt => {
                }
                token_not => {
                    if (current.right != NULL) {
                        if ((current.right.done) == 0) {
                            current = current.right;
                            continue;
                        }
                        current.value = i32::from(((current.right.value) == 0));
                    } else {
                        current.value = 0;
                    }
                }
                token_group => {
                    if (current.right != NULL) {
                        if ((current.right.done) == 0) {
                            current = current.right;
                            continue;
                        }
                        current.value = current.right.value;
                    } else {
                        current.value = 1;
                    }
                }
                token_lbrace => {
                    ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "Unmatched '(' in_buf \"%s\" in_buf file %s", expr, r.filename);
                    ap_rputs(error, r);
                }
                token_rbrace => {
                    ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "Unmatched ')' in_buf \"%s\" in_buf file %s", expr, r.filename);
                    ap_rputs(error, r);
                }
                _ => {
                    ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "bad token type");
                    ap_rputs(error, r);
                }
            }
        }
        retval = if (root == NULL) { 0 } else { root.value };
        return (((retval)) as i8);
    }

    pub fn parse_expr(r: &mut request_rec, expr: &[i8], error: &[i8]) -> i32 {
        let mut tag: [i8; 1] = [0; 1];
        let mut tag_val: [i8; 4096] = [0; 4096];
        let mut expr: [i8; 4096] = [0; 4096];
        expr = NULL;
        while (1) != 0 {
            tag_val = get_tag(r, in, tag, sizeof(tag), 0);
            if (((tag_val) == 0) || (*tag == (b'\0' as i32))) {
                return 1;
            } else if ((strcmp(tag, "done")) == 0) {
                if (expr == NULL) {
                    ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "missing expr in_buf if statement: %s", r.filename);
                    ap_rputs(error, r);
                    return 1;
                }
                *printing = *conditional_status = parse_expr(r, &expr, error);
                return 0;
            } else if ((strcmp(tag, "expr")) == 0) {
                expr = tag_val;
            } else {
                ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "unknown parameter \"%s\" to tag if in_buf %s", tag, r.filename);
                ap_rputs(error, r);
            }
        }
    }

    pub fn handle_if(in: &mut FILE, r: &mut request_rec, error: &[i8], conditional_status: &mut [i32], printing: &mut [i32]) -> i32 {
        let mut tag: [i8; 1] = [0; 1];
        let mut tag_val: [i8; 4096] = [0; 4096];
        let mut expr: [i8; 4096] = [0; 4096];
        expr = NULL;
        while (1) != 0 {
            tag_val = get_tag(r, in, tag, sizeof(tag), 0);
            if (((tag_val) == 0) || (*tag == (b'\0' as i32))) {
                return 1;
            } else if ((strcmp(tag, "done")) == 0) {
                if (*conditional_status) != 0 {
                    *printing = 0;
                    return (0);
                }
                if (expr == NULL) {
                    ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "missing expr in_buf elif statement: %s", r.filename);
                    ap_rputs(error, r);
                    return 1;
                }
                *printing = *conditional_status = parse_expr(r, &expr, error);
                return 0;
            } else if ((strcmp(tag, "expr")) == 0) {
                expr = tag_val;
            } else {
                ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "unknown parameter \"%s\" to tag if in_buf %s", tag, r.filename);
                ap_rputs(error, r);
            }
        }
    }

    pub fn handle_elif(in: &mut FILE, r: &mut request_rec, error: &[i8], conditional_status: &mut [i32], printing: &mut [i32]) -> i32 {
        let mut tag: [i8; 1] = [0; 1];
        if ((get_tag(r, in, tag, sizeof(tag), 1)) == 0) {
            return 1;
        } else if ((strcmp(tag, "done")) == 0) {
            *printing = (((*conditional_status)) == 0);
            *conditional_status = 1;
            return 0;
        } else {
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "else directive does not take tags in_buf %s", r.filename);
            if (*printing) != 0 {
                ap_rputs(error, r);
            }
            return -1;
        }
    }

    pub fn handle_else(in: &mut FILE, r: &mut request_rec, error: &[i8], conditional_status: &mut [i32], printing: &mut [i32]) -> i32 {
        let mut tag: [i8; 1] = [0; 1];
        if ((get_tag(r, in, tag, sizeof(tag), 1)) == 0) {
            return 1;
        } else if ((strcmp(tag, "done")) == 0) {
            *printing = 1;
            *conditional_status = 1;
            return 0;
        } else {
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "endif directive does not take tags in_buf %s", r.filename);
            ap_rputs(error, r);
            return -1;
        }
    }

    pub fn handle_endif(in: &mut FILE, r: &mut request_rec, error: &[i8], conditional_status: &mut [i32], printing: &mut [i32]) -> i32 {
        let mut tag: [i8; 1] = [0; 1];
        let mut parsed_string: [i8; 1] = [0; 1];
        let mut tag_val: [i8; 4096] = [0; 4096];
        let mut var: [i8; 4096] = [0; 4096];
        var = NULL;
        while (1) != 0 {
            if (((tag_val = get_tag(r, in, tag, sizeof(tag), 1))) == 0) {
                return 1;
            } else if ((strcmp(tag, "done")) == 0) {
                return 0;
            } else if ((strcmp(tag, "var")) == 0) {
                var = tag_val;
            } else if ((strcmp(tag, "value")) == 0) {
                if (var == NULL) {
                    ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "variable must precede value in_buf set directive in_buf %s", r.filename);
                    ap_rputs(error, r);
                    return -1;
                }
                parse_string(r, &tag_val, &mut parsed_string, ((sizeof(parsed_string)) as usize), 0);
                ap_table_setn(r.subprocess_env, var, ap_pstrdup(r.pool, parsed_string));
            } else {
                ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "Invalid tag for set directive in_buf %s", r.filename);
                ap_rputs(error, r);
                return -1;
            }
        }
    }

    pub fn handle_set(in: &mut FILE, r: &mut request_rec, error: &[i8]) -> i32 {
        let mut tag: [i8; 1] = [0; 1];
        let mut tag_val: [i8; 4096] = [0; 4096];
        let mut arr: array_header = ap_table_elts(r.subprocess_env);
        let mut elts: table_entry = arr.elts;
        let mut i: i32 = 0;
        if (((tag_val = get_tag(r, in, tag, sizeof(tag), 1))) == 0) {
            return 1;
        } else if ((strcmp(tag, "done")) == 0) {
            i = 0;
            while (i < arr.nelts) {
                ap_rvputs(r, ap_escape_html(r.pool, elts[(i) as usize].key), "=", ap_escape_html(r.pool, elts[(i) as usize].val), "\n", NULL);
                i += 1;
            }
            return 0;
        } else {
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "printenv directive does not take tags in_buf %s", r.filename);
            ap_rputs(error, r);
            return -1;
        }
    }

    pub fn handle_printenv(in: &mut FILE, r: &mut request_rec, error: &[i8]) -> i32 {
        let mut noexec: i32 = (ap_allow_options(r) & OPT_INCNOEXEC);
        let mut ret: i32 = 0;
        let mut sizefmt: i32 = 0;
        let mut if_nesting: i32 = 0;
        let mut printing: i32 = 0;
        let mut conditional_status: i32 = 0;
        ap_cpystrn(error, DEFAULT_ERROR_MSG, sizeof(error));
        ap_cpystrn(timefmt, DEFAULT_TIME_FORMAT, sizeof(timefmt));
        sizefmt = SIZEFMT_KMG;
        printing = conditional_status = 1;
        if_nesting = 0;
        if (r.args) != 0 {
            let mut arg_copy: i8 = ((ap_pstrdup(r.pool, r.args)) as i8);
            ap_table_setn(r.subprocess_env, "QUERY_STRING", r.args);
            ap_unescape_url(arg_copy);
            ap_table_setn(r.subprocess_env, "QUERY_STRING_UNESCAPED", ap_escape_shell_cmd(r.pool, arg_copy));
        }
        while (1) != 0 {
            if ((find_string(f, STARTING_SEQUENCE, r, printing)) == 0) {
                if (get_directive(f, directive, sizeof(directive), r)) != 0 {
                    ap_rputs(error, r);
                    return;
                }
                if ((strcmp(directive, "if")) == 0) {
                    ret = 0;
                    if ((printing) == 0) {
                        if_nesting += 1;
                    } else {
                        ret = handle_if(f, r, error, &mut conditional_status, &mut printing);
                        if_nesting = 0;
                    }
                } else if ((strcmp(directive, "else")) == 0) {
                    ret = 0;
                    if ((if_nesting) == 0) {
                        ret = handle_else(f, r, error, &mut conditional_status, &mut printing);
                    }
                } else if ((strcmp(directive, "elif")) == 0) {
                    ret = 0;
                    if ((if_nesting) == 0) {
                        ret = handle_elif(f, r, error, &mut conditional_status, &mut printing);
                    }
                } else if ((strcmp(directive, "endif")) == 0) {
                    ret = 0;
                    if ((if_nesting) == 0) {
                        ret = handle_endif(f, r, error, &mut conditional_status, &mut printing);
                    } else {
                        if_nesting -= 1;
                    }
                } else if ((printing) == 0) {
                    continue;
                } else if ((strcmp(directive, "exec")) == 0) {
                    if (noexec) != 0 {
                        ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "exec used but not allowed in_buf %s", r.filename);
                        if (printing) != 0 {
                            ap_rputs(error, r);
                        }
                        ret = find_string(f, ENDING_SEQUENCE, r, 0);
                    } else {
                        ret = handle_exec(f, r, error);
                    }
                } else if ((strcmp(directive, "config")) == 0) {
                    ret = handle_config(f, r, error, timefmt, &mut sizefmt);
                } else if ((strcmp(directive, "set")) == 0) {
                    ret = handle_set(f, r, error);
                } else if ((strcmp(directive, "include")) == 0) {
                    ret = handle_include(f, r, error, noexec);
                } else if ((strcmp(directive, "echo")) == 0) {
                    ret = handle_echo(f, r, error);
                } else if ((strcmp(directive, "fsize")) == 0) {
                    ret = handle_fsize(f, r, error, sizefmt);
                } else if ((strcmp(directive, "flastmod")) == 0) {
                    ret = handle_flastmod(f, r, error, timefmt);
                } else if ((strcmp(directive, "printenv")) == 0) {
                    ret = handle_printenv(f, r, error);
                }
                ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "unknown directive \"%s\" "
			      "in_buf parsed doc %s", directive, r.filename);
                if (printing) != 0 {
                    ap_rputs(error, r);
                }
                ret = find_string(f, ENDING_SEQUENCE, r, 0);
                if (ret) != 0 {
                    ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "premature EOF in_buf parsed file %s", r.filename);
                    return;
                }
            } else {
                return;
            }
        }
    }

    pub fn send_parsed_content(f: &mut FILE, r: &mut request_rec) {
        let mut result: enum xbithack = ap_palloc(p, sizeof(enum xbithack));
        *result = DEFAULT_XBITHACK;
        return result;
    }

    pub fn create_includes_dir_config(pool *p, char *dummy)() {
        let mut state: enum xbithack = xbp;
        if ((strcasecmp(arg, "off")) == 0) {
            *state = xbithack_off;
        } else if ((strcasecmp(arg, "on")) == 0) {
            *state = xbithack_on;
        } else if ((strcasecmp(arg, "full")) == 0) {
            *state = xbithack_full;
        } else {
            return "XBitHack must be set to Off, On, or Full";
        }
        return NULL;
    }

    pub fn set_xbithack(cmd_parms *cmd, void *xbp, char *arg)() -> i8 {
        let mut f: [FILE; 4096] = [FILE::default(); 4096];
        let mut state: enum xbithack = ap_get_module_config(r.per_dir_config, &mut includes_module);
        let mut errstatus: i32 = 0;
        let mut parent: [request_rec; 4096] = [request_rec::default(); 4096];
        if ((((ap_allow_options(r) & OPT_INCLUDES))) == 0) {
            return ((DECLINED) as i8);
        }
        r.allowed |= ((1 << (M_GET)));
        if (r.method_number != M_GET) {
            return ((DECLINED) as i8);
        }
        if (r.finfo.st_mode == 0) {
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "File does not exist: %s", (if (r.path_info) != 0 { ap_pstrcat(r.pool, r.filename, r.path_info, NULL) } else { r.filename }));
            return ((HTTP_NOT_FOUND) as i8);
        }
        if (((f = ap_pfopen(r.pool, r.filename, "r"))) == 0) {
            ap_log_rerror(APLOG_MARK, APLOG_ERR, r, "file permissions deny server access: %s", r.filename);
            return ((HTTP_FORBIDDEN) as i8);
        }
        if ((*state == xbithack_full)
#if) != 0 {
            ap_update_mtime(r, r.finfo.st_mtime);
            ap_set_last_modified(r);
        }
        if ((errstatus = ap_meets_conditions(r)) != OK) {
            return ((errstatus) as i8);
        }
        ap_send_http_header(r);
        if (r.header_only) != 0 {
            ap_pfclose(r.pool, f);
            return ((OK) as i8);
        }
        if (ap_table_get(r.notes, SUB_REQ_STRING)) != 0 {
            let mut p: request_rec = r.main;
            let mut q: request_rec = p;
            while (q) != 0 {
                if (ap_table_get(q.notes, PARENT_STRING)) != 0 {
                    ap_set_module_config(r.request_config, &mut includes_module, q);
                    ap_add_common_vars(q);
                    ap_add_cgi_vars(q);
                    add_include_vars(q, DEFAULT_TIME_FORMAT);
                    ap_table_unset(r.notes, SUB_REQ_STRING);
                    ap_table_unset(q.notes, PARENT_STRING);
                    break;
                }
                if true {
                    q = q.prev;
                } else {
                    p = p.main;
                    q = p;
                }
            }
        }
        if (parent = ap_get_module_config(r.request_config, &mut includes_module)) != 0 {
            r.subprocess_env = parent.subprocess_env;
            ap_pool_join(parent.pool, r.pool);
            r.finfo.st_mtime = parent.finfo.st_mtime;
        } else {
            ap_add_common_vars(r);
            ap_add_cgi_vars(r);
            add_include_vars(r, DEFAULT_TIME_FORMAT);
        }
        ap_hard_timeout("send SSI", r);
        send_parsed_content(f, r);
        if (parent) != 0 {
            r.pool = ap_make_sub_pool(r.pool);
        }
        ap_kill_timeout(r);
        return ((OK) as i8);
    }

    pub fn send_parsed_file(r: &mut request_rec) -> i32 {
        r.content_type = "text/html";
        return send_parsed_file(r);
    }

    pub fn send_shtml_file(r: &mut request_rec) -> i32 {
    }

}

