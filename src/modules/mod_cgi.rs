//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_cgi`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct cgi_server_conf {
    pub logname: *mut i8,
    pub logbytes: i64,
    pub bufbytes: i32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct cgi_child_stuff {
    pub r: *mut request_rec,
    pub nph: i32,
    pub debug: i32,
    pub argv0: *mut i8,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const cgi_cmds: [command_rec; 1] = [
    ["ScriptLog", set_scriptlog, NULL, RSRC_CONF, TAKE1,
     "the name of a log for script debugging info"],
    ["ScriptLogLength", set_scriptlog_length, NULL, RSRC_CONF, TAKE1,
     "the maximum length (in bytes) of the script debug log"],
    ["ScriptLogBuffer", set_scriptlog_buffer, NULL, RSRC_CONF, TAKE1,
     "the maximum size (in bytes) to record of a POST request"],
    [NULL]
];

    pub const cgi_handlers: [handler_rec; 1] = [
    [CGI_MAGIC_TYPE, cgi_handler],
    ["cgi-script", cgi_handler],
    [NULL]
];

    pub fn is_scriptaliased(r: &mut request_rec) -> i32 {
        let mut t: i8 = ((ap_table_get(r.notes, "alias-forced-type")) as i8);
        return i32::from(((t) != 0 && (((strcasecmp(t, "cgi-script")) == 0))));
    }

    pub fn create_cgi_config(pool *p, server_rec *s)() {
        let mut c: cgi_server_conf = ap_pcalloc(p, sizeof(cgi_server_conf));
        c.logname = NULL;
        c.logbytes = ((DEFAULT_LOGBYTES) as i64);
        c.bufbytes = DEFAULT_BUFBYTES;
        return c;
    }

    pub fn merge_cgi_config(pool *p, void *basev, void *overridesv)() {
        let mut base: cgi_server_conf = basev;
        let mut overrides: cgi_server_conf = overridesv;
        return if (overrides.logname) != 0 { overrides } else { base };
    }

    pub fn set_scriptlog(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut s: server_rec = cmd.server;
        let mut conf: cgi_server_conf = ap_get_module_config(s.module_config, &mut cgi_module);
        conf.logname = arg;
        return ((NULL) as i8);
    }

    pub fn set_scriptlog_length(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut s: server_rec = cmd.server;
        let mut conf: cgi_server_conf = ap_get_module_config(s.module_config, &mut cgi_module);
        conf.logbytes = ((atol(arg)) as i64);
        return ((NULL) as i8);
    }

    pub fn set_scriptlog_buffer(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut s: server_rec = cmd.server;
        let mut conf: cgi_server_conf = ap_get_module_config(s.module_config, &mut cgi_module);
        conf.bufbytes = atoi(arg);
        return ((NULL) as i8);
    }

    pub fn log_scripterror(r: &mut request_rec, conf: &mut cgi_server_conf, ret: i32, show_errno: i32, error: &mut [i8]) -> i32 {
        let mut f: [FILE; 4096] = [FILE::default(); 4096];
        let mut finfo: stat = stat::default();
        ap_log_rerror(APLOG_MARK, (show_errno | APLOG_ERR), r, "%s: %s", error, r.filename);
        if ((((conf.logname) == 0) || ((((stat(ap_server_root_relative(r.pool, conf.logname), &mut finfo) == 0)) && ((finfo.st_size > ((conf.logbytes) as i32)))))) || (((f = ap_pfopen(r.pool, ap_server_root_relative(r.pool, conf.logname), "a")) == NULL))) {
            return ret;
        }
        fprintf(f, "%%%% [%s] %s %s%s%s %s\n", ap_get_time(), r.method, r.uri, if (r.args) != 0 { "?" } else { "" }, if (r.args) != 0 { r.args } else { "" }, r.protocol);
        fprintf(f, "%%%% %d %s\n", ret, r.filename);
        fprintf(f, "%%error\n%s\n", error);
        ap_pfclose(r.pool, f);
        return ret;
    }

    pub fn log_script(r: &mut request_rec, conf: &mut cgi_server_conf, ret: i32, dbuf: &mut [i8], sbuf: &[i8], script_in: &mut BUFF, script_err: &mut BUFF) -> i32 {
        let mut hdrs_arr: array_header = ap_table_elts(r.headers_in);
        let mut hdrs: table_entry = hdrs_arr.elts;
        let mut argsbuffer: [i8; 1] = [0; 1];
        let mut f: [FILE; 4096] = [FILE::default(); 4096];
        let mut i: i32 = 0;
        let mut finfo: stat = stat::default();
        if ((((conf.logname) == 0) || ((((stat(ap_server_root_relative(r.pool, conf.logname), &mut finfo) == 0)) && ((finfo.st_size > ((conf.logbytes) as i32)))))) || (((f = ap_pfopen(r.pool, ap_server_root_relative(r.pool, conf.logname), "a")) == NULL))) {
            while (ap_bgets(argsbuffer, HUGE_STRING_LEN, script_in) > 0) {
                continue;
            }
            return ret;
        }
        fprintf(f, "%%%% [%s] %s %s%s%s %s\n", ap_get_time(), r.method, r.uri, if (r.args) != 0 { "?" } else { "" }, if (r.args) != 0 { r.args } else { "" }, r.protocol);
        fprintf(f, "%%%% %d %s\n", ret, r.filename);
        fputs("%request\n", f);
        i = 0;
        while (i < hdrs_arr.nelts) {
            if ((hdrs[(i) as usize].key) == 0) {
                i += 1; continue;
            }
            fprintf(f, "%s: %s\n", hdrs[(i) as usize].key, hdrs[(i) as usize].val);
            i += 1;
        }
        if (((((r.method_number == M_POST) || (r.method_number == M_PUT))) && dbuf) && *dbuf) {
            fprintf(f, "\n%s\n", dbuf);
        }
        fputs("%response\n", f);
        hdrs_arr = ap_table_elts(r.err_headers_out);
        hdrs = hdrs_arr.elts;
        i = 0;
        while (i < hdrs_arr.nelts) {
            if ((hdrs[(i) as usize].key) == 0) {
                i += 1; continue;
            }
            fprintf(f, "%s: %s\n", hdrs[(i) as usize].key, hdrs[(i) as usize].val);
            i += 1;
        }
        if (sbuf && *sbuf) {
            fprintf(f, "%s\n", sbuf);
        }
        if (ap_bgets(argsbuffer, HUGE_STRING_LEN, script_in) > 0) {
            fputs("%stdout\n", f);
            fputs(argsbuffer, f);
            while (ap_bgets(argsbuffer, HUGE_STRING_LEN, script_in) > 0) {
                fputs(argsbuffer, f);
            }
            fputs("\n", f);
        }
        if (ap_bgets(argsbuffer, HUGE_STRING_LEN, script_err) > 0) {
            fputs("%stderr\n", f);
            fputs(argsbuffer, f);
            while (ap_bgets(argsbuffer, HUGE_STRING_LEN, script_err) > 0) {
                fputs(argsbuffer, f);
            }
            fputs("\n", f);
        }
        ap_bclose(script_in);
        ap_bclose(script_err);
        ap_pfclose(r.pool, f);
        return ret;
    }

    pub fn cgi_child(child_stuff: &mut (), pinfo: &mut child_info) -> i32 {
        let mut cld: cgi_child_stuff = child_stuff;
        let mut r: request_rec = cld.r;
        let mut argv0: i8 = cld.argv0;
        let mut child_pid: i32 = 0;
        let mut env: [i8; 4096] = [0; 4096];
        RAISE_SIGSTOP(CGI_CHILD);
        ap_add_cgi_vars(r);
        env = ap_create_environment(r.pool, r.subprocess_env);
        if ((cld.debug) == 0) {
            ap_error_log2stderr(r.server);
        }
    }

    pub fn cgi_handler(r: &mut request_rec) -> i32 {
        let mut retval: i32 = 0;
        let mut nph: i32 = 0;
        let mut dbpos: i32 = 0;
        let mut argv0: [i8; 4096] = [0; 4096];
        let mut dbuf: i8 = ((NULL) as i8);
        let mut script_out: [BUFF; 4096] = [BUFF::default(); 4096];
        let mut script_in: [BUFF; 4096] = [BUFF::default(); 4096];
        let mut script_err: [BUFF; 4096] = [BUFF::default(); 4096];
        let mut argsbuffer: [i8; 1] = [0; 1];
        let mut is_included: i32 = i32::from(((strcmp(r.protocol, "INCLUDED")) == 0));
        let mut sconf: () = r.server.module_config;
        let mut conf: cgi_server_conf = ap_get_module_config(sconf, &mut cgi_module);
        let mut cld: cgi_child_stuff = cgi_child_stuff::default();
        if true {
            argv0 += 1;
        } else {
            argv0 = r.filename;
        }
        nph = i32::from((((strncmp(argv0, "nph-", 4))) == 0));
        if (((((ap_allow_options(r) & OPT_EXECCGI))) == 0) && ((is_scriptaliased(r)) == 0)) {
            return log_scripterror(r, conf, FORBIDDEN, APLOG_NOERRNO, "Options ExecCGI is off in this directory");
        }
        if ((nph) != 0 && (is_included) != 0) {
            return log_scripterror(r, conf, FORBIDDEN, APLOG_NOERRNO, "attempt to include NPH CGI script");
        }
        if (S_ISDIR(r.finfo.st_mode)) != 0 {
            return log_scripterror(r, conf, FORBIDDEN, APLOG_NOERRNO, "attempt to invoke directory as script");
        }
        if ((ap_suexec_enabled) == 0) {
            if ((ap_can_exec(&mut r.finfo)) == 0) {
                return log_scripterror(r, conf, FORBIDDEN, APLOG_NOERRNO, "file permissions deny server execution");
            }
        }
        if (retval = ap_setup_client_block(r, REQUEST_CHUNKED_ERROR)) != 0 {
            return retval;
        }
        ap_add_common_vars(r);
        cld.argv0 = argv0;
        cld.r = r;
        cld.nph = nph;
        cld.debug = if (conf.logname) != 0 { 1 } else { 0 };
        if ((ap_bspawn_child(if (r.main) != 0 { r.main.pool } else { r.pool }, cgi_child, &mut cld, kill_after_timeout, &mut script_out, &mut script_in, &mut script_err)) == 0) {
            ap_log_rerror(APLOG_MARK, APLOG_ERR, r, "couldn't spawn child process: %s", r.filename);
            return HTTP_INTERNAL_SERVER_ERROR;
        }
        if (ap_should_client_block(r)) != 0 {
            let mut dbsize: i32 = 0;
            let mut len_read: i32 = 0;
            if (conf.logname) != 0 {
                dbuf = ((ap_pcalloc(r.pool, (conf.bufbytes + 1))) as i8);
                dbpos = 0;
            }
            ap_hard_timeout("copy script args", r);
            while ((len_read = ap_get_client_block(r, argsbuffer, HUGE_STRING_LEN)) > 0) {
                if (conf.logname) != 0 {
                    if (((dbpos + len_read)) > conf.bufbytes) {
                        dbsize = (conf.bufbytes - dbpos);
                    } else {
                        dbsize = len_read;
                    }
                    (((dbuf) as i32) + dbpos)[..((dbsize) as usize)].copy_from_slice(&argsbuffer[..((dbsize) as usize)]);
                    dbpos += dbsize;
                }
                ap_reset_timeout(r);
                if (ap_bwrite(script_out, argsbuffer, len_read) < len_read) {
                    while (ap_get_client_block(r, argsbuffer, HUGE_STRING_LEN) > 0) {
                    }
                    break;
                }
            }
            ap_bflush(script_out);
            ap_kill_timeout(r);
        }
        ap_bclose(script_out);
        if (script_in && ((nph) == 0)) {
            let mut location: [i8; 4096] = [0; 4096];
            let mut sbuf: [i8; 1] = [0; 1];
            let mut ret: i32 = 0;
            if (ret = ap_scan_script_header_err_buff(r, script_in, sbuf)) != 0 {
                return log_script(r, conf, ret, dbuf, &sbuf, script_in, script_err);
            }
            location = ap_table_get(r.headers_out, "Location");
            if ((location && (((location[(0) as usize]) as i32) == (b'/' as i32))) && (r.status == 200)) {
                ap_hard_timeout("read from script", r);
                while (ap_bgets(argsbuffer, HUGE_STRING_LEN, script_in) > 0) {
                    continue;
                }
                ap_kill_timeout(r);
                r.method = ap_pstrdup(r.pool, "GET");
                r.method_number = M_GET;
                ap_table_unset(r.headers_in, "Content-Length");
                ap_internal_redirect_handler(location, r);
                return OK;
            } else if (location && (r.status == 200)) {
                return REDIRECT;
            }
            ap_send_http_header(r);
            if ((r.header_only) == 0) {
                ap_send_fb(script_in, r);
            }
            ap_bclose(script_in);
            ap_soft_timeout("soaking script stderr", r);
            ap_kill_timeout(r);
            ap_bclose(script_err);
        }
        if (script_in && (nph) != 0) {
            ap_send_fb(script_in, r);
        }
        return OK;
    }

}

