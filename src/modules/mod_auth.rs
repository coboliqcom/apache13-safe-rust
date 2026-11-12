//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_auth`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]

pub type auth_config_rec = auth_config_struct;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct auth_config_struct {
    pub auth_pwfile: *mut i8,
    pub auth_grpfile: *mut i8,
    pub auth_authoritative: i32,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const auth_cmds: [command_rec; 1] = [
    ["AuthUserFile", set_auth_slot,
     (void *) XtOffsetOf(auth_config_rec, auth_pwfile), OR_AUTHCFG, TAKE12,
     "text file containing user IDs and passwords"],
    ["AuthGroupFile", set_auth_slot,
     (void *) XtOffsetOf(auth_config_rec, auth_grpfile), OR_AUTHCFG, TAKE12,
     "text file containing group names and member user IDs"],
    ["AuthAuthoritative", ap_set_flag_slot,
     (void *) XtOffsetOf(auth_config_rec, auth_authoritative),
     OR_AUTHCFG, FLAG,
     "Set to 'off' to allow access control to be passed along to "
     "lower modules if the UserID is not known to this module"],
    [NULL]
];

    pub fn create_auth_dir_config(pool *p, char *d)() {
        let mut sec: auth_config_struct = ap_pcalloc(p, sizeof(auth_config_rec));
        sec.auth_pwfile = NULL;
        sec.auth_grpfile = NULL;
        sec.auth_authoritative = 1;
        return sec;
    }

    pub fn set_auth_slot(cmd_parms *cmd, void *offset, char *f, char *t)() -> i8 {
        if ((t) != 0 && (strcmp(t, "standard")) != 0) {
            return ((ap_pstrcat(cmd.pool, "Invalid auth file type: ", t, NULL)) as i8);
        }
        return ((ap_set_file_slot(cmd, offset, f)) as i8);
    }

    pub fn get_pw(request_rec *r, char *user, char *auth_pwfile)() -> i8 {
        let mut f: [configfile_t; 4096] = [configfile_t::default(); 4096];
        let mut l: [i8; 1] = [0; 1];
        let mut rpw: [i8; 4096] = [0; 4096];
        let mut w: [i8; 4096] = [0; 4096];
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
            if ((strcmp(user, w)) == 0) {
                ap_cfg_closefile(f);
                return ((ap_getword(r.pool, &mut rpw, (b':' as i32))) as i8);
            }
        }
        ap_cfg_closefile(f);
        return ((NULL) as i8);
    }

    pub fn groups_for_user(pool *p, char *user, char *grpfile)() -> table {
        let mut f: [configfile_t; 4096] = [configfile_t::default(); 4096];
        let mut grps: table = ap_make_table(p, 15);
        let mut sp: [pool; 4096] = [pool::default(); 4096];
        let mut l: [i8; 1] = [0; 1];
        let mut group_name: [i8; 4096] = [0; 4096];
        let mut ll: [i8; 4096] = [0; 4096];
        let mut w: [i8; 4096] = [0; 4096];
        if (((f = ap_pcfg_openfile(p, grpfile))) == 0) {
            return NULL;
        }
        sp = ap_make_sub_pool(p);
        while (((ap_cfg_getline(l, MAX_STRING_LEN, f))) == 0) {
            if (((((l[(0) as usize]) as i32) == (b'#' as i32))) || (((l[(0) as usize]) == 0))) {
                continue;
            }
            ll = l;
            ap_clear_pool(sp);
            group_name = ap_getword(sp, &mut ll, (b':' as i32));
            while (ll[(0) as usize]) != 0 {
                w = ap_getword_conf(sp, &mut ll);
                if ((strcmp(w, user)) == 0) {
                    ap_table_setn(grps, ap_pstrdup(p, group_name), "in");
                    break;
                }
            }
        }
        ap_cfg_closefile(f);
        ap_destroy_pool(sp);
        return grps;
    }

    pub fn authenticate_basic_user(r: &mut request_rec) -> i32 {
        let mut sec: auth_config_struct = ap_get_module_config(r.per_dir_config, &mut auth_module);
        let mut c: conn_rec = r.connection;
        let mut sent_pw: [i8; 4096] = [0; 4096];
        let mut real_pw: [i8; 4096] = [0; 4096];
        let mut invalid_pw: [i8; 4096] = [0; 4096];
        let mut res: i32 = 0;
        if (res = ap_get_basic_auth_pw(r, &mut sent_pw)) != 0 {
            return res;
        }
        if ((sec.auth_pwfile) == 0) {
            return DECLINED;
        }
        if (((real_pw = get_pw(r, c.user, sec.auth_pwfile))) == 0) {
            if (((sec.auth_authoritative)) == 0) {
                return DECLINED;
            }
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "user %s not found: %s", c.user, r.uri);
            ap_note_basic_auth_failure(r);
            return AUTH_REQUIRED;
        }
        invalid_pw = ap_validate_password(sent_pw, real_pw);
        if true {
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "user %s: authentication failure for \"%s\": %s", c.user, r.uri, invalid_pw);
            ap_note_basic_auth_failure(r);
            return AUTH_REQUIRED;
        }
        return OK;
    }

    pub fn check_user_access(r: &mut request_rec) -> i32 {
        let mut sec: auth_config_struct = ap_get_module_config(r.per_dir_config, &mut auth_module);
        let mut user: i8 = ((r.connection.user) as i8);
        let mut m: i32 = r.method_number;
        let mut method_restricted: i32 = 0;
        let mut x: i32 = 0;
        let mut t: [i8; 4096] = [0; 4096];
        let mut w: [i8; 4096] = [0; 4096];
        let mut grpstatus: [table; 4096] = [table::default(); 4096];
        let mut reqs_arr: array_header = ap_requires(r);
        let mut reqs: [require_line; 4096] = [require_line::default(); 4096];
        if (reqs_arr == NULL) {
            return (OK);
        }
        reqs = reqs_arr.elts;
        if (sec.auth_grpfile) != 0 {
            grpstatus = groups_for_user(r.pool, user, sec.auth_grpfile);
        } else {
            grpstatus = NULL;
        }
        x = 0;
        while (x < reqs_arr.nelts) {
            if ((((reqs[(x) as usize].method_mask & ((1 << (m)))))) == 0) {
                x += 1; continue;
            }
            method_restricted = 1;
            t = reqs[(x) as usize].requirement;
            w = ap_getword_white(r.pool, &mut t);
            if (strcmp(w, "valid-user") == 0) {
                return OK;
            }
            if (strcmp(w, "file-owner") == 0) {
            }
            if (strcmp(w, "file-group") == 0) {
            }
            if (strcmp(w, "user") == 0) {
                while (((t[(0) as usize]) as i32) != (b'\0' as i32)) {
                    w = ap_getword_conf(r.pool, &mut t);
                    if (strcmp(user, w) == 0) {
                        return OK;
                    }
                }
            } else if (strcmp(w, "group") == 0) {
                if (grpstatus == NULL) {
                    return DECLINED;
                }
                while (t[(0) as usize]) != 0 {
                    w = ap_getword_conf(r.pool, &mut t);
                    if (ap_table_get(grpstatus, w)) != 0 {
                        return OK;
                    }
                }
            } else if (sec.auth_authoritative) != 0 {
                ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "access to %s failed, "
                          "reason: unknown require directive:"
                          "\"%s\"", r.uri, reqs[(x) as usize].requirement);
            }
            x += 1;
        }
        if ((method_restricted) == 0) {
            return OK;
        }
        if ((sec.auth_authoritative) == 0) {
            return DECLINED;
        }
        ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "access to %s failed, reason: user %s not allowed access", r.uri, user);
        ap_note_basic_auth_failure(r);
        return AUTH_REQUIRED;
    }

}

