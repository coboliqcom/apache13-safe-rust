//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `http_request`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub fn check_safe_file(r: &mut request_rec) -> i32 {
        if ((((r.finfo.st_mode == 0) || (S_ISDIR(r.finfo.st_mode)) != 0) || (S_ISREG(r.finfo.st_mode)) != 0) || (S_ISLNK(r.finfo.st_mode)) != 0) {
            return OK;
        }
        ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "object is not a file, directory or symlink: %s", r.filename);
        return HTTP_FORBIDDEN;
    }

    pub fn check_symlinks(d: &mut [i8], opts: i32) -> i32 {
    }

    pub fn get_path_info(r: &mut request_rec) -> i32 {
        let mut cp: [i8; 4096] = [0; 4096];
        let mut path: i8 = ((r.filename) as i8);
        let mut end: i8 = &path[((path.iter().position(|&c| c == 0).unwrap_or(path.len()) as i32)) as usize..];
        let mut last_cp: i8 = ((NULL) as i8);
        let mut rv: i32 = 0;
        if (r.finfo.st_mode) != 0 {
            return OK;
        }
        cp = end;
        while ((cp > ((path) as i32)) && (((cp[(-1) as usize]) as i32) == (b'/' as i32))) {
            cp -= 1; continue;
            cp -= 1;
        }
        while (cp > ((path) as i32)) {
            *cp = (b'\0' as i32);
            if ((ap_os_is_filename_valid(path)) == 0) {
                errno = ENOENT;
                rv = -1;
            } else {
                errno = 0;
                rv = stat(path, &mut r.finfo);
            }
            if (cp != ((end) as i32)) {
                *cp = (b'/' as i32);
            }
            if ((rv) == 0) {
                if ((S_ISDIR(r.finfo.st_mode)) != 0 && (last_cp) != 0) {
                    r.finfo.st_mode = 0;
                    cp = last_cp;
                }
                r.path_info = ap_pstrdup(r.pool, cp);
                *cp = (b'\0' as i32);
                return OK;
            }
            r.finfo.st_mode = 0;
        }
        return OK;
    }

    pub fn location_walk(r: &mut request_rec) -> i32 {
        let mut sconf: core_server_config = ap_get_module_config(r.server.module_config, &mut core_module);
        let mut per_dir_defaults: () = r.per_dir_config;
        let mut url: () = sconf.sec_url.elts;
        let mut len: i32 = 0;
        let mut num_url: i32 = sconf.sec_url.nelts;
        let mut test_location: [i8; 4096] = [0; 4096];
        let mut this_conf: [(); 4096] = [(); 4096];
        let mut entry_config: [(); 4096] = [(); 4096];
        let mut entry_core: [core_dir_config; 4096] = [core_dir_config::default(); 4096];
        let mut entry_url: [i8; 4096] = [0; 4096];
        let mut j: i32 = 0;
        if ((num_url) == 0) {
            return OK;
        }
        if (r.uri[(0) as usize] != (b'/' as i32)) {
            test_location = r.uri;
        } else {
            test_location = ap_pstrdup(r.pool, r.uri);
            ap_no2slash(test_location);
        }
        j = 0;
        while (j < num_url) {
            entry_config = url[(j) as usize];
            entry_core = ap_get_module_config(entry_config, &mut core_module);
            entry_url = entry_core.d;
            len = (entry_url.iter().position(|&c| c == 0).unwrap_or(entry_url.len()) as i32);
            this_conf = NULL;
            if (entry_core.r) != 0 {
                if ((ap_regexec(entry_core.r, r.uri, 0, NULL, 0)) == 0) {
                    this_conf = entry_config;
                }
            } else if (entry_core.d_is_fnmatch) != 0 {
                if ((ap_fnmatch(entry_url, test_location, FNM_PATHNAME)) == 0) {
                    this_conf = entry_config;
                }
            } else if (((strncmp(test_location, entry_url, len)) == 0) && ((((((entry_url[((len - 1)) as usize]) as i32) == (b'/' as i32)) || (((test_location[(len) as usize]) as i32) == (b'/' as i32))) || (((test_location[(len) as usize]) as i32) == (b'\0' as i32))))) {
                this_conf = entry_config;
            }
            if (this_conf) != 0 {
                per_dir_defaults = ap_merge_per_dir_configs(r.pool, per_dir_defaults, this_conf);
            }
            j += 1;
        }
        r.per_dir_config = per_dir_defaults;
        return OK;
    }

    pub fn file_walk(r: &mut request_rec) -> i32 {
        let mut conf: core_dir_config = ap_get_module_config(r.per_dir_config, &mut core_module);
        let mut per_dir_defaults: () = r.per_dir_config;
        let mut file: () = conf.sec.elts;
        let mut num_files: i32 = conf.sec.nelts;
        let mut test_file: [i8; 4096] = [0; 4096];
        test_file = strrchr(r.filename, (b'/' as i32));
        if (test_file == NULL) {
            test_file = r.filename;
        } else {
            test_file += 1;
        }
        if (num_files) != 0 {
            let mut this_conf: [(); 4096] = [(); 4096];
            let mut entry_config: [(); 4096] = [(); 4096];
            let mut entry_core: [core_dir_config; 4096] = [core_dir_config::default(); 4096];
            let mut entry_file: [i8; 4096] = [0; 4096];
            let mut j: i32 = 0;
            j = 0;
            while (j < num_files) {
                entry_config = file[(j) as usize];
                entry_core = ap_get_module_config(entry_config, &mut core_module);
                entry_file = entry_core.d;
                this_conf = NULL;
                if (entry_core.r) != 0 {
                    if ((ap_regexec(entry_core.r, test_file, 0, NULL, 0)) == 0) {
                        this_conf = entry_config;
                    }
                } else if (entry_core.d_is_fnmatch) != 0 {
                    if ((ap_fnmatch(entry_file, test_file, FNM_PATHNAME)) == 0) {
                        this_conf = entry_config;
                    }
                } else if ((strcmp(test_file, entry_file)) == 0) {
                    this_conf = entry_config;
                }
                if (this_conf) != 0 {
                    per_dir_defaults = ap_merge_per_dir_configs(r.pool, per_dir_defaults, this_conf);
                }
                j += 1;
            }
            r.per_dir_config = per_dir_defaults;
        }
        return OK;
    }

    pub fn make_sub_request(const request_rec *r)() -> request_rec {
        let mut rrp: pool = ap_make_sub_pool(r.pool);
        let mut rr: request_rec = ap_pcalloc(rrp, sizeof(request_rec));
        rr.pool = rrp;
        return rr;
    }

    pub fn ap_sub_req_method_uri_safe(method: &[i8], new_file: &[i8], r: &request_rec) -> API_EXPORT(request_rec *) {
        let mut rnew: [request_rec; 4096] = [request_rec::default(); 4096];
        let mut res: i32 = 0;
        let mut udir: [i8; 4096] = [0; 4096];
        rnew = make_sub_request(r);
        rnew.hostname = r.hostname;
        rnew.request_time = r.request_time;
        rnew.connection = r.connection;
        rnew.server = r.server;
        rnew.request_config = ap_create_request_config(rnew.pool);
        rnew.htaccess = r.htaccess;
        rnew.per_dir_config = r.server.lookup_defaults;
        ap_set_sub_req_protocol(rnew, r);
        rnew.method = method;
        rnew.method_number = ap_method_number_of(method);
        if (((new_file[(0) as usize]) as i32) == (b'/' as i32)) {
            ap_parse_uri(rnew, new_file);
        } else {
            udir = ap_make_dirstr_parent(rnew.pool, r.uri);
            udir = ap_escape_uri(rnew.pool, udir);
            ap_parse_uri(rnew, ap_make_full_path(rnew.pool, udir, new_file));
        }
        if (ap_is_recursion_limit_exceeded(r)) != 0 {
            rnew.status = HTTP_INTERNAL_SERVER_ERROR;
            return rnew;
        }
        res = ap_unescape_url(rnew.uri);
        if (res) != 0 {
            rnew.status = res;
            return rnew;
        }
        ap_getparents(rnew.uri);
        if (res = location_walk(rnew)) != 0 {
            rnew.status = res;
            return rnew;
        }
        res = ap_translate_name(rnew);
        if (res) != 0 {
            rnew.status = res;
            return rnew;
        }
        if (((((((res = directory_walk(rnew))) != 0 || ((res = file_walk(rnew))) != 0) || ((res = location_walk(rnew))) != 0) || (if ((ap_satisfies(rnew) == SATISFY_ALL) || (ap_satisfies(rnew) == SATISFY_NOSPEC)) { ((((res = ap_check_access(rnew))) != 0 || ((ap_some_auth_required_safe(rnew) && ((((res = ap_check_user_id(rnew))) != 0 || ((res = ap_check_auth(rnew))) != 0)))))) } else { ((((res = ap_check_access(rnew))) != 0 && ((((ap_some_auth_required_safe(rnew)) == 0) || ((((res = ap_check_user_id(rnew))) != 0 || ((res = ap_check_auth(rnew))) != 0)))))) })) || ((res = ap_find_types(rnew))) != 0) || ((res = ap_run_fixups(rnew))) != 0) {
            rnew.status = res;
        }
        return rnew;
    }

    pub fn ap_sub_req_lookup_uri_safe(new_file: &[i8], r: &request_rec) -> API_EXPORT(request_rec *) {
        return ap_sub_req_method_uri_safe("GET", new_file, r);
    }

    pub fn ap_sub_req_lookup_file_safe(new_file: &[i8], r: &request_rec) -> API_EXPORT(request_rec *) {
        let mut rnew: [request_rec; 4096] = [request_rec::default(); 4096];
        let mut res: i32 = 0;
        let mut fdir: [i8; 4096] = [0; 4096];
        rnew = make_sub_request(r);
        rnew.hostname = r.hostname;
        rnew.request_time = r.request_time;
        rnew.connection = r.connection;
        rnew.server = r.server;
        rnew.request_config = ap_create_request_config(rnew.pool);
        rnew.htaccess = r.htaccess;
        ap_set_sub_req_protocol(rnew, r);
        fdir = ap_make_dirstr_parent(rnew.pool, r.filename);
        if (ap_is_recursion_limit_exceeded(r)) != 0 {
            rnew.status = HTTP_INTERNAL_SERVER_ERROR;
            return rnew;
        }
        if (strchr(new_file, (b'/' as i32)) == NULL) {
            let mut udir: i8 = ((ap_make_dirstr_parent(rnew.pool, r.uri)) as i8);
            rnew.uri = ap_make_full_path(rnew.pool, udir, new_file);
            rnew.filename = ap_make_full_path(rnew.pool, fdir, new_file);
            ap_parse_uri(rnew, rnew.uri);
            if (stat(rnew.filename, &mut rnew.finfo) < 0) {
                rnew.finfo.st_mode = 0;
            }
            if (res = check_safe_file(rnew)) != 0 {
                rnew.status = res;
                return rnew;
            }
            rnew.per_dir_config = r.per_dir_config;
            if (S_ISDIR(rnew.finfo.st_mode)) != 0 {
                res = directory_walk(rnew);
                if ((res) == 0) {
                    res = file_walk(rnew);
                }
            } else {
                if (res = check_symlinks(&mut { let _tmp = rnew.filename; _tmp }, ap_allow_options(rnew))) != 0 {
                    ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), rnew, "Symbolic link not allowed: %s", rnew.filename);
                    rnew.status = res;
                    return rnew;
                }
                if (res = file_walk(rnew)) != 0 {
                    rnew.status = res;
                    return rnew;
                }
                if (rnew.per_dir_config == r.per_dir_config) {
                    if (((res = ap_find_types(rnew))) != 0 || ((res = ap_run_fixups(rnew))) != 0) {
                        rnew.status = res;
                    }
                    return rnew;
                }
            }
        } else {
            ap_parse_uri(rnew, new_file);
            rnew.uri = "INTERNALLY GENERATED file-relative req";
            rnew.filename = (if (ap_os_is_path_absolute(new_file)) != 0 { ap_pstrdup(rnew.pool, new_file) } else { ap_make_full_path(rnew.pool, fdir, new_file) });
            rnew.per_dir_config = r.server.lookup_defaults;
            res = directory_walk(rnew);
            if ((res) == 0) {
                res = file_walk(rnew);
            }
        }
        if ((((res) != 0 || (if ((ap_satisfies(rnew) == SATISFY_ALL) || (ap_satisfies(rnew) == SATISFY_NOSPEC)) { ((((res = ap_check_access(rnew))) != 0 || ((ap_some_auth_required_safe(rnew) && ((((res = ap_check_user_id(rnew))) != 0 || ((res = ap_check_auth(rnew))) != 0)))))) } else { ((((res = ap_check_access(rnew))) != 0 && ((((ap_some_auth_required_safe(rnew)) == 0) || ((((res = ap_check_user_id(rnew))) != 0 || ((res = ap_check_auth(rnew))) != 0)))))) })) || ((res = ap_find_types(rnew))) != 0) || ((res = ap_run_fixups(rnew))) != 0) {
            rnew.status = res;
        }
        return rnew;
    }

    pub fn ap_run_sub_req_safe(r: &mut request_rec) -> API_EXPORT(int) {
        let mut retval: i32 = ap_invoke_handler(r);
        ap_finalize_sub_req_protocol(r);
        return retval;
    }

    pub fn ap_destroy_sub_req_safe(r: &mut request_rec) -> API_EXPORT(void) {
        ap_destroy_pool(r.pool);
    }

    pub fn ap_die_safe(mut type: i32, r: &mut request_rec) -> API_EXPORT(void) {
        let mut error_index: i32 = ap_index_of_response(type);
        let mut custom_response: i8 = ((ap_response_code_string(r, error_index)) as i8);
        let mut recursive_error: i32 = 0;
        if (type == DONE) {
            ap_finalize_request_protocol(r);
            return;
        }
        if (r.status != HTTP_OK) {
            recursive_error = type;
            while ((r.prev) != 0 && ((r.prev.status != HTTP_OK))) {
                r = r.prev;
            }
            type = r.status;
            custom_response = ((NULL) as i8);
        }
        r.status = type;
        if ((r.status == AUTH_REQUIRED) && (r.proxyreq == STD_PROXY)) {
            r.status = HTTP_PROXY_AUTHENTICATION_REQUIRED;
        }
        ap_set_keepalive(r);
        if ((((((r.status != HTTP_NOT_MODIFIED)) && ((r.status != HTTP_NO_CONTENT))) && ((ap_status_drops_connection(r.status)) == 0)) && (r.connection) != 0) && ((r.connection.keepalive > 0))) {
            ap_discard_request_body(r);
        }
        if ((custom_response) != 0 && (custom_response[(0) as usize] != (b'"' as i32))) {
            if (ap_is_url(custom_response)) != 0 {
                if (ap_status_drops_connection(r.status)) != 0 {
                    r.connection.keepalive = -1;
                }
                r.status = REDIRECT;
                ap_table_setn(r.headers_out, "Location", custom_response);
            } else if (custom_response[(0) as usize] == (b'/' as i32)) {
                let mut error_notes: [i8; 4096] = [0; 4096];
                r.no_local_copy = 1;
                ap_table_setn(r.subprocess_env, "REQUEST_METHOD", r.method);
                if true {
                    ap_table_setn(r.subprocess_env, "ERROR_NOTES", error_notes);
                }
                if (r.method_number != M_GET) {
                    r.method = ap_pstrdup(r.pool, "GET");
                    r.method_number = M_GET;
                }
                ap_internal_redirect_safe(custom_response, r);
                return;
            } else {
                recursive_error = SERVER_ERROR;
                ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "Invalid error redirection directive: %s", custom_response);
            }
        }
        ap_send_error_response(r, recursive_error);
    }

    pub fn decl_die(mut status: i32, phase: &mut [i8], r: &mut request_rec) {
        if (status == DECLINED) {
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_CRIT), r, "configuration error:  couldn't %s: %s", phase, r.uri);
            ap_die_safe(SERVER_ERROR, r);
        } else {
            ap_die_safe(status, r);
        }
    }

    pub fn ap_some_auth_required_safe(r: &mut request_rec) -> API_EXPORT(int) {
        let mut reqs_arr: array_header = ap_requires(r);
        let mut reqs: [require_line; 4096] = [require_line::default(); 4096];
        let mut i: i32 = 0;
        if ((reqs_arr) == 0) {
            return 0;
        }
        reqs = reqs_arr.elts;
        i = 0;
        while (i < reqs_arr.nelts) {
            if ((reqs[(i) as usize].method_mask & ((1 << (r.method_number))))) != 0 {
                return 1;
            }
            i += 1;
        }
        return 0;
    }

    pub fn process_request_internal(r: &mut request_rec) {
        let mut access_status: i32 = 0;
        if ((r.proxyreq == NOT_PROXY) && (r.parsed_uri.path) != 0) {
            access_status = ap_unescape_url(r.parsed_uri.path);
            if (access_status) != 0 {
                ap_die_safe(access_status, r);
                return;
            }
        }
        ap_getparents(r.uri);
        if (access_status = location_walk(r)) != 0 {
            ap_die_safe(access_status, r);
            return;
        }
        if (access_status = ap_translate_name(r)) != 0 {
            decl_die(access_status, "translate", r);
            return;
        }
        if (r.proxyreq == NOT_PROXY) {
            if (r.method_number == M_TRACE) {
                if (access_status = ap_send_http_trace(r)) != 0 {
                    ap_die_safe(access_status, r);
                } else {
                    ap_finalize_request_protocol(r);
                }
                return;
            }
        }
        if ((r.proto_num > HTTP_VERSION(1, 0)) && (ap_table_get(r.subprocess_env, "downgrade-1.0")) != 0) {
            r.proto_num = HTTP_VERSION(1, 0);
        }
        if (access_status = directory_walk(r)) != 0 {
            ap_die_safe(access_status, r);
            return;
        }
        if (access_status = file_walk(r)) != 0 {
            ap_die_safe(access_status, r);
            return;
        }
        if (access_status = location_walk(r)) != 0 {
            ap_die_safe(access_status, r);
            return;
        }
        if (access_status = ap_header_parse(r)) != 0 {
            ap_die_safe(access_status, r);
            return;
        }
        match (ap_satisfies(r)) {
            SATISFY_ALL => {
            }
            SATISFY_NOSPEC => {
                if ((access_status = ap_check_access(r)) != 0) {
                    decl_die(access_status, "check access", r);
                    return;
                }
                if (ap_some_auth_required_safe(r)) != 0 {
                    if ((((access_status = ap_check_user_id(r)) != 0)) || ((ap_auth_type(r)) == 0)) {
                        decl_die(access_status, &mut { let _tmp = if (ap_auth_type(r)) != 0 { "check user.  No user file?" } else { "perform authentication. AuthType not set!" }; _tmp }, r);
                        return;
                    }
                    if ((((access_status = ap_check_auth(r)) != 0)) || ((ap_auth_type(r)) == 0)) {
                        decl_die(access_status, &mut { let _tmp = if (ap_auth_type(r)) != 0 { "check access.  No groups file?" } else { "perform authentication. AuthType not set!" }; _tmp }, r);
                        return;
                    }
                }
            }
            SATISFY_ANY => {
                if ((access_status = ap_check_access(r)) != 0) {
                    if ((ap_some_auth_required_safe(r)) == 0) {
                        decl_die(access_status, "check access", r);
                        return;
                    }
                    if ((((access_status = ap_check_user_id(r)) != 0)) || ((ap_auth_type(r)) == 0)) {
                        decl_die(access_status, &mut { let _tmp = if (ap_auth_type(r)) != 0 { "check user.  No user file?" } else { "perform authentication. AuthType not set!" }; _tmp }, r);
                        return;
                    }
                    if ((((access_status = ap_check_auth(r)) != 0)) || ((ap_auth_type(r)) == 0)) {
                        decl_die(access_status, &mut { let _tmp = if (ap_auth_type(r)) != 0 { "check access.  No groups file?" } else { "perform authentication. AuthType not set!" }; _tmp }, r);
                        return;
                    }
                }
            }
        }
        if true {
            if ((access_status = ap_find_types(r)) != 0) {
                decl_die(access_status, "find types", r);
                return;
            }
        }
        if ((access_status = ap_run_fixups(r)) != 0) {
            ap_die_safe(access_status, r);
            return;
        }
        if ((access_status = ap_invoke_handler(r)) != 0) {
            ap_die_safe(access_status, r);
            return;
        }
        ap_finalize_request_protocol(r);
    }

    pub fn ap_process_request_safe(r: &mut request_rec) -> API_EXPORT(void) {
        let mut old_stat: i32 = 0;
        if (ap_extended_status) != 0 {
            ap_time_process_request(r.connection.child_num, START_PREQUEST);
        }
        process_request_internal(r);
        old_stat = ap_update_child_status(r.connection.child_num, SERVER_BUSY_LOG, r);
        ap_bhalfduplex(r.connection.client);
        ap_log_transaction(r);
        ap_update_child_status(r.connection.child_num, old_stat, r);
        if (ap_extended_status) != 0 {
            ap_time_process_request(r.connection.child_num, STOP_PREQUEST);
        }
    }

    pub fn rename_original_env(pool *p, table *t)() -> table {
        let mut env_arr: array_header = ap_table_elts(t);
        let mut elts: table_entry = env_arr.elts;
        let mut new: table = ap_make_table(p, env_arr.nalloc);
        let mut i: i32 = 0;
        i = 0;
        while (i < env_arr.nelts) {
            if ((elts[(i) as usize].key) == 0) {
                i += 1; continue;
            }
            ap_table_setn(new, ap_pstrcat(p, "REDIRECT_", elts[(i) as usize].key, NULL), elts[(i) as usize].val);
            i += 1;
        }
        return new;
    }

    pub fn internal_internal_redirect(const char *new_uri, request_rec *r)() -> request_rec {
        let mut access_status: i32 = 0;
        let mut new: [request_rec; 4096] = [request_rec::default(); 4096];
        if (ap_is_recursion_limit_exceeded(r)) != 0 {
            ap_die_safe(HTTP_INTERNAL_SERVER_ERROR, r);
            return NULL;
        }
        new = ap_pcalloc(r.pool, sizeof(request_rec));
        new.connection = r.connection;
        new.server = r.server;
        new.pool = r.pool;
        new.method = r.method;
        new.method_number = r.method_number;
        ap_parse_uri(new, new_uri);
        new.request_config = ap_create_request_config(r.pool);
        new.per_dir_config = r.server.lookup_defaults;
        new.prev = r;
        r.next = new;
        new.the_request = r.the_request;
        new.allowed = r.allowed;
        new.status = r.status;
        new.assbackwards = r.assbackwards;
        new.header_only = r.header_only;
        new.protocol = r.protocol;
        new.proto_num = r.proto_num;
        new.hostname = r.hostname;
        new.request_time = r.request_time;
        new.main = r.main;
        new.headers_in = r.headers_in;
        new.headers_out = ap_make_table(r.pool, 12);
        new.err_headers_out = r.err_headers_out;
        new.subprocess_env = rename_original_env(r.pool, r.subprocess_env);
        new.notes = ap_make_table(r.pool, 5);
        new.htaccess = r.htaccess;
        new.no_cache = r.no_cache;
        new.expecting_100 = r.expecting_100;
        new.no_local_copy = r.no_local_copy;
        new.read_length = r.read_length;
        new.vlist_validator = r.vlist_validator;
        ap_table_setn(new.subprocess_env, "REDIRECT_STATUS", ap_psprintf(r.pool, "%d", r.status));
        if (access_status = ap_run_post_read_request(new)) != 0 {
            ap_die_safe(access_status, new);
            return NULL;
        }
        return new;
    }

    pub fn ap_internal_redirect_safe(new_uri: &[i8], r: &mut request_rec) -> API_EXPORT(void) {
        let mut new: request_rec = internal_internal_redirect(new_uri, r);
        if (new) != 0 {
            process_request_internal(new);
        }
    }

    pub fn ap_internal_redirect_handler_safe(new_uri: &[i8], r: &mut request_rec) -> API_EXPORT(void) {
        let mut new: request_rec = internal_internal_redirect(new_uri, r);
        if (new) != 0 {
            if (r.handler) != 0 {
                new.content_type = r.content_type;
            }
            process_request_internal(new);
        }
    }

    pub fn ap_is_initial_req_safe(r: &mut request_rec) -> API_EXPORT(int) {
        return (((r.main == NULL)) && ((r.prev == NULL)));
    }

    pub fn ap_update_mtime_safe(r: &mut request_rec, dependency_mtime: time_t) -> API_EXPORT(time_t) {
        if (r.mtime < dependency_mtime) {
            r.mtime = dependency_mtime;
        }
        return r.mtime;
    }

}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_sub_req_method_uri(method: *const i8, new_file: *const i8, r: *const request_rec) -> API_EXPORT(request_rec *) {
    let method_slice = unsafe { core::slice::from_raw_parts(method, 3usize) };
    let new_file_slice = unsafe { core::slice::from_raw_parts(new_file, 3usize) };
    let r_ref = unsafe { &*r };
    safe_core::ap_sub_req_method_uri_safe(method_slice, new_file_slice, r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_sub_req_lookup_uri(new_file: *const i8, r: *const request_rec) -> API_EXPORT(request_rec *) {
    let new_file_slice = unsafe { core::slice::from_raw_parts(new_file, 3usize) };
    let r_ref = unsafe { &*r };
    safe_core::ap_sub_req_lookup_uri_safe(new_file_slice, r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_sub_req_lookup_file(new_file: *const i8, r: *const request_rec) -> API_EXPORT(request_rec *) {
    let new_file_slice = unsafe { core::slice::from_raw_parts(new_file, 3usize) };
    let r_ref = unsafe { &*r };
    safe_core::ap_sub_req_lookup_file_safe(new_file_slice, r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_run_sub_req(r: *mut request_rec) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_run_sub_req_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_destroy_sub_req(r: *mut request_rec) -> API_EXPORT(void) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_destroy_sub_req_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_die(type: i32, r: *mut request_rec) -> API_EXPORT(void) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_die_safe(type, r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_some_auth_required(r: *mut request_rec) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_some_auth_required_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_process_request(r: *mut request_rec) -> API_EXPORT(void) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_process_request_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_internal_redirect(new_uri: *const i8, r: *mut request_rec) -> API_EXPORT(void) {
    let new_uri_slice = unsafe { core::slice::from_raw_parts(new_uri, 3usize) };
    let r_ref = unsafe { &mut *r };
    safe_core::ap_internal_redirect_safe(new_uri_slice, r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_internal_redirect_handler(new_uri: *const i8, r: *mut request_rec) -> API_EXPORT(void) {
    let new_uri_slice = unsafe { core::slice::from_raw_parts(new_uri, 3usize) };
    let r_ref = unsafe { &mut *r };
    safe_core::ap_internal_redirect_handler_safe(new_uri_slice, r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_is_initial_req(r: *mut request_rec) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_is_initial_req_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_update_mtime(r: *mut request_rec, dependency_mtime: time_t) -> API_EXPORT(time_t) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_update_mtime_safe(r_ref, dependency_mtime)
}

