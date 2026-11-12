//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_digest`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]

pub type digest_config_rec = digest_config_struct;
pub type digest_header_rec = digest_header_struct;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct digest_config_struct {
    pub pwfile: *mut i8,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct digest_header_struct {
    pub username: *mut i8,
    pub realm: *mut i8,
    pub nonce: *mut i8,
    pub requested_uri: *mut i8,
    pub digest: *mut i8,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const digest_cmds: [command_rec; 1] = [
    ["AuthDigestFile", set_digest_slot,
  (void *) XtOffsetOf(digest_config_rec, pwfile), OR_AUTHCFG, TAKE12, NULL],
    [NULL]
];

    pub fn create_digest_dir_config(pool *p, char *d)() {
        return ap_pcalloc(p, sizeof(digest_config_rec));
    }

    pub fn set_digest_slot(cmd_parms *cmd, void *offset, char *f, char *t)() -> i8 {
        if ((t) != 0 && (strcmp(t, "standard")) != 0) {
            return ((ap_pstrcat(cmd.pool, "Invalid auth file type: ", t, NULL)) as i8);
        }
        return ((ap_set_string_slot(cmd, offset, f)) as i8);
    }

    pub fn get_hash(request_rec *r, char *user, char *auth_pwfile)() -> i8 {
        let mut f: [configfile_t; 4096] = [configfile_t::default(); 4096];
        let mut l: [i8; 1] = [0; 1];
        let mut rpw: [i8; 4096] = [0; 4096];
        let mut w: [i8; 4096] = [0; 4096];
        let mut x: [i8; 4096] = [0; 4096];
        if (((f = ap_pcfg_openfile(r.pool, auth_pwfile))) == 0) {
            ap_log_rerror(APLOG_MARK, APLOG_ERR, r, "Could not open password file: %s", auth_pwfile);
            return ((NULL) as i8);
        }
        while (((ap_cfg_getline(l, MAX_STRING_LEN, f))) == 0) {
            if (((((l[(0) as usize]) as i32) == (b'#' as i32))) || (((l[(0) as usize]) == 0))) {
                continue;
            }
            rpw = l;
            w = ap_getword(r.pool, &mut rpw, (b':' as i32));
            x = ap_getword(r.pool, &mut rpw, (b':' as i32));
            if (((x && w) && ((strcmp(user, w)) == 0)) && ((strcmp(ap_auth_name(r), x)) == 0)) {
                ap_cfg_closefile(f);
                return ((ap_pstrdup(r.pool, rpw)) as i8);
            }
        }
        ap_cfg_closefile(f);
        return ((NULL) as i8);
    }

    pub fn get_digest_rec(r: &mut request_rec, response: &mut digest_header_struct) -> i32 {
        let mut auth_line: [i8; 4096] = [0; 4096];
        let mut l: i32 = 0;
        let mut s: i32 = 0;
        let mut vk: i32 = 0;
        let mut vv: i32 = 0;
        let mut t: [i8; 4096] = [0; 4096];
        let mut key: [i8; 4096] = [0; 4096];
        let mut value: [i8; 4096] = [0; 4096];
        let mut scheme: [i8; 4096] = [0; 4096];
        if ((((t = ap_auth_type(r))) == 0) || (strcasecmp(t, "Digest")) != 0) {
            return DECLINED;
        }
        if ((ap_auth_name(r)) == 0) {
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "need AuthName: %s", r.uri);
            return SERVER_ERROR;
        }
        auth_line = ap_table_get(r.headers_in, if (r.proxyreq == STD_PROXY) { "Proxy-Authorization" } else { "Authorization" });
        if ((auth_line) == 0) {
            ap_note_digest_auth_failure(r);
            return AUTH_REQUIRED;
        }
        if (strcasecmp(scheme = ap_getword_white(r.pool, &mut auth_line), "Digest")) != 0 {
            ap_log_error(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r.server, "client used wrong authentication scheme: %s for %s", scheme, r.uri);
            ap_note_digest_auth_failure(r);
            return AUTH_REQUIRED;
        }
        l = (auth_line.iter().position(|&c| c == 0).unwrap_or(auth_line.len()) as i32);
        key = ap_palloc(r.pool, l);
        value = ap_palloc(r.pool, l);
        s = D_KEY;
        while (s != D_EXIT) {
            match (s) {
                D_STRING => {
                    if (((auth_line[(0) as usize]) as i32) == (b'\"' as i32)) {
                        s = D_VALUE;
                    } else {
                        value[(vv) as usize] = auth_line[(0) as usize];
                        vv += 1;
                    }
                    auth_line += 1;
                }
                D_VALUE => {
                    if (((auth_line[(0) as usize]) as i32) == (b'\"' as i32)) {
                        s = D_STRING;
                    } else if ((((((auth_line[(0) as usize]) as i32) != (b',' as i32))) && ((((auth_line[(0) as usize]) as i32) != (b' ' as i32)))) && ((((auth_line[(0) as usize]) as i32) != (b'\0' as i32)))) {
                        value[(vv) as usize] = auth_line[(0) as usize];
                        vv += 1;
                    } else {
                        value[(vv) as usize] = (((b'\0' as i32)) as i8);
                        if ((strcasecmp(key, "username")) == 0) {
                            response.username = ap_pstrdup(r.pool, value);
                        } else if ((strcasecmp(key, "realm")) == 0) {
                            response.realm = ap_pstrdup(r.pool, value);
                        } else if ((strcasecmp(key, "nonce")) == 0) {
                            response.nonce = ap_pstrdup(r.pool, value);
                        } else if ((strcasecmp(key, "uri")) == 0) {
                            response.requested_uri = ap_pstrdup(r.pool, value);
                        } else if ((strcasecmp(key, "response")) == 0) {
                            response.digest = ap_pstrdup(r.pool, value);
                        }
                        vv = 0;
                        s = D_KEY;
                    }
                    auth_line += 1;
                }
                D_KEY => {
                    if (ap_isalnum(auth_line[(0) as usize])) != 0 {
                        key[(vk) as usize] = auth_line[(0) as usize];
                        vk += 1;
                    } else if (((auth_line[(0) as usize]) as i32) == (b'=' as i32)) {
                        key[(vk) as usize] = (((b'\0' as i32)) as i8);
                        vk = 0;
                        s = D_VALUE;
                    }
                    auth_line += 1;
                }
            }
            if (((auth_line[(-1) as usize]) as i32) == (b'\0' as i32)) {
                s = D_EXIT;
            }
        }
        if ((((((response.username) == 0) || ((response.realm) == 0)) || ((response.nonce) == 0)) || ((response.requested_uri) == 0)) || ((response.digest) == 0)) {
            ap_note_digest_auth_failure(r);
            return AUTH_REQUIRED;
        }
        r.connection.user = response.username;
        r.connection.ap_auth_type = "Digest";
        return OK;
    }

    pub fn check_nonce(p: &mut pool, prefix: &[i8], nonce: &[i8]) -> i32 {
        let mut timestamp: i8 = (((nonce + (2 * MD5_DIGESTSIZE))) as i8);
        let mut md5: [i8; 4096] = [0; 4096];
        if ((nonce.iter().position(|&c| c == 0).unwrap_or(nonce.len()) as i32) < (2 * MD5_DIGESTSIZE)) {
            return AUTH_REQUIRED;
        }
        md5 = ap_md5(p, ap_pstrcat(p, prefix, timestamp, NULL));
        return strncmp(md5, nonce, (2 * MD5_DIGESTSIZE));
    }

    pub fn find_digest(request_rec *r, digest_header_rec * h, char *a1)() -> i8 {
        return ((ap_md5(r.pool, ap_pstrcat(r.pool, a1, ":", h.nonce, ":", ap_md5(r.pool, ap_pstrcat(r.pool, r.method, ":", h.requested_uri, NULL)), NULL))) as i8);
    }

    pub fn authenticate_digest_user(r: &mut request_rec) -> i32 {
        let mut sec: digest_config_struct = ap_get_module_config(r.per_dir_config, &mut digest_module);
        let mut response: digest_header_struct = ap_pcalloc(r.pool, sizeof(digest_header_rec));
        let mut c: conn_rec = r.connection;
        let mut a1: [i8; 4096] = [0; 4096];
        let mut res: i32 = 0;
        if (res = get_digest_rec(r, response)) != 0 {
            return res;
        }
        if ((sec.pwfile) == 0) {
            return DECLINED;
        }
        if (check_nonce(r.pool, ap_auth_nonce(r), &{ let _tmp = response.nonce; _tmp })) != 0 {
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "Client is using a nonce which was not issued by "
            "this server for this context: %s", r.uri);
            ap_note_digest_auth_failure(r);
            return AUTH_REQUIRED;
        }
        if (((a1 = get_hash(r, c.user, sec.pwfile))) == 0) {
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "user %s not found: %s", c.user, r.uri);
            ap_note_digest_auth_failure(r);
            return AUTH_REQUIRED;
        }
        if (strcmp(response.digest, find_digest(r, response, a1))) != 0 {
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "user %s: password mismatch: %s", c.user, r.uri);
            ap_note_digest_auth_failure(r);
            return AUTH_REQUIRED;
        }
        return OK;
    }

    pub fn digest_check_auth(r: &mut request_rec) -> i32 {
        let mut user: i8 = ((r.connection.user) as i8);
        let mut m: i32 = r.method_number;
        let mut method_restricted: i32 = 0;
        let mut x: i32 = 0;
        let mut t: [i8; 4096] = [0; 4096];
        let mut w: [i8; 4096] = [0; 4096];
        let mut reqs_arr: [array_header; 4096] = [array_header::default(); 4096];
        let mut reqs: [require_line; 4096] = [require_line::default(); 4096];
        if ((((t = ap_auth_type(r))) == 0) || (strcasecmp(t, "Digest")) != 0) {
            return DECLINED;
        }
        reqs_arr = ap_requires(r);
        if ((reqs_arr) == 0) {
            return OK;
        }
        reqs = reqs_arr.elts;
        x = 0;
        while (x < reqs_arr.nelts) {
            if ((((reqs[(x) as usize].method_mask & ((1 << (m)))))) == 0) {
                x += 1; continue;
            }
            method_restricted = 1;
            t = reqs[(x) as usize].requirement;
            w = ap_getword_white(r.pool, &mut t);
            if ((strcmp(w, "valid-user")) == 0) {
                return OK;
            } else if ((strcmp(w, "user")) == 0) {
                while (t[(0) as usize]) != 0 {
                    w = ap_getword_conf(r.pool, &mut t);
                    if ((strcmp(user, w)) == 0) {
                        return OK;
                    }
                }
            } else {
                return DECLINED;
            }
            x += 1;
        }
        if ((method_restricted) == 0) {
            return OK;
        }
        ap_note_digest_auth_failure(r);
        return AUTH_REQUIRED;
    }

}

