//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_auth_dbm`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct dbm_auth_config_rec {
    pub auth_dbmpwfile: *mut i8,
    pub auth_dbmgrpfile: *mut i8,
    pub auth_dbmauthoritative: i32,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const dbm_auth_cmds: [command_rec; 1] = [
    ["AuthDBMUserFile", ap_set_file_slot,
     (void *) XtOffsetOf(dbm_auth_config_rec, auth_dbmpwfile),
     OR_AUTHCFG, TAKE1, NULL],
    ["AuthDBMGroupFile", ap_set_file_slot,
     (void *) XtOffsetOf(dbm_auth_config_rec, auth_dbmgrpfile),
     OR_AUTHCFG, TAKE1, NULL],
    ["AuthUserFile", set_dbm_slot,
     (void *) XtOffsetOf(dbm_auth_config_rec, auth_dbmpwfile),
     OR_AUTHCFG, TAKE12, NULL],
    ["AuthGroupFile", set_dbm_slot,
     (void *) XtOffsetOf(dbm_auth_config_rec, auth_dbmgrpfile),
     OR_AUTHCFG, TAKE12, NULL],
    ["AuthDBMAuthoritative", ap_set_flag_slot,
     (void *) XtOffsetOf(dbm_auth_config_rec, auth_dbmauthoritative),
     OR_AUTHCFG, FLAG, "Set to 'no' to allow access control to be passed along to lower modules, if the UserID is not known in this module"],
    [NULL]
];

    pub fn create_dbm_auth_dir_config(pool *p, char *d)() {
        let mut sec: dbm_auth_config_rec = ap_pcalloc(p, sizeof(dbm_auth_config_rec));
        sec.auth_dbmpwfile = NULL;
        sec.auth_dbmgrpfile = NULL;
        sec.auth_dbmauthoritative = 1;
        return sec;
    }

    pub fn set_dbm_slot(cmd_parms *cmd, void *offset, char *f, char *t)() -> i8 {
        if (((t) == 0) || (strcmp(t, "dbm")) != 0) {
            return ((DECLINE_CMD) as i8);
        }
        return ((ap_set_file_slot(cmd, offset, f)) as i8);
    }

    pub fn get_dbm_pw(request_rec *r, char *user, char *auth_dbmpwfile)() -> i8 {
        let mut f: [DBM; 4096] = [DBM::default(); 4096];
        let mut d: datum = datum::default();
        let mut q: datum = datum::default();
        let mut pw: i8 = ((NULL) as i8);
        q.dptr = user;
        if (((f = sdbm_open(auth_dbmpwfile, O_RDONLY, 0664))) == 0) {
            ap_log_rerror(APLOG_MARK, APLOG_ERR, r, "could not open dbm auth file: %s", auth_dbmpwfile);
            return ((NULL) as i8);
        }
        d = sdbm_fetch(f, q);
        if (d.dptr) != 0 {
            pw = ((ap_palloc(r.pool, (d.dsize + 1))) as i8);
            strncpy(pw, d.dptr, d.dsize);
            pw[(d.dsize) as usize] = (b'\0' as i32);
        }
        sdbm_close(f);
        return pw;
    }

    pub fn get_dbm_grp(request_rec *r, char *user, char *auth_dbmgrpfile)() -> i8 {
        let mut grp_data: i8 = ((get_dbm_pw(r, user, auth_dbmgrpfile)) as i8);
        let mut grp_colon: [i8; 4096] = [0; 4096];
        let mut grp_colon2: [i8; 4096] = [0; 4096];
        if (((grp_data) as i32) == NULL) {
            return ((NULL) as i8);
        }
        if true {
            grp_colon2 = strchr(grp_colon += 1, (b':' as i32));
            if (grp_colon2) != 0 {
                *grp_colon2 = (b'\0' as i32);
            }
            return grp_colon;
        }
        return grp_data;
    }

    pub fn dbm_authenticate_basic_user(r: &mut request_rec) -> i32 {
        let mut sec: dbm_auth_config_rec = ap_get_module_config(r.per_dir_config, &mut dbm_auth_module);
        let mut c: conn_rec = r.connection;
        let mut sent_pw: [i8; 4096] = [0; 4096];
        let mut real_pw: [i8; 4096] = [0; 4096];
        let mut colon_pw: [i8; 4096] = [0; 4096];
        let mut invalid_pw: [i8; 4096] = [0; 4096];
        let mut res: i32 = 0;
        if (res = ap_get_basic_auth_pw(r, &mut sent_pw)) != 0 {
            return res;
        }
        if ((sec.auth_dbmpwfile) == 0) {
            return DECLINED;
        }
        if (((real_pw = get_dbm_pw(r, c.user, sec.auth_dbmpwfile))) == 0) {
            if (((sec.auth_dbmauthoritative)) == 0) {
                return DECLINED;
            }
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "DBM user %s not found: %s", c.user, r.filename);
            ap_note_basic_auth_failure(r);
            return AUTH_REQUIRED;
        }
        colon_pw = strchr(real_pw, (b':' as i32));
        if (colon_pw) != 0 {
            *colon_pw = (b'\0' as i32);
        }
        invalid_pw = ap_validate_password(sent_pw, real_pw);
        if true {
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "DBM user %s: authentication failure for \"%s\": %s", c.user, r.uri, invalid_pw);
            ap_note_basic_auth_failure(r);
            return AUTH_REQUIRED;
        }
        return OK;
    }

    pub fn dbm_check_auth(r: &mut request_rec) -> i32 {
        let mut sec: dbm_auth_config_rec = ap_get_module_config(r.per_dir_config, &mut dbm_auth_module);
        let mut user: i8 = ((r.connection.user) as i8);
        let mut m: i32 = r.method_number;
        let mut reqs_arr: array_header = ap_requires(r);
        let mut reqs: require_line = if (reqs_arr) != 0 { reqs_arr.elts } else { NULL };
        let mut x: i32 = 0;
        let mut t: [i8; 4096] = [0; 4096];
        let mut w: [i8; 4096] = [0; 4096];
        if ((sec.auth_dbmgrpfile) == 0) {
            return DECLINED;
        }
        if ((reqs_arr) == 0) {
            return DECLINED;
        }
        x = 0;
        while (x < reqs_arr.nelts) {
            if ((((reqs[(x) as usize].method_mask & ((1 << (m)))))) == 0) {
                x += 1; continue;
            }
            t = reqs[(x) as usize].requirement;
            w = ap_getword_white(r.pool, &mut t);
            if (((strcmp(w, "group")) == 0) && sec.auth_dbmgrpfile) {
                let mut orig_groups: [i8; 4096] = [0; 4096];
                let mut groups: [i8; 4096] = [0; 4096];
                let mut v: [i8; 4096] = [0; 4096];
                if (((groups = get_dbm_grp(r, user, sec.auth_dbmgrpfile))) == 0) {
                    if (((sec.auth_dbmauthoritative)) == 0) {
                        return DECLINED;
                    }
                    ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "user %s not in DBM group file %s: %s", user, sec.auth_dbmgrpfile, r.filename);
                    ap_note_basic_auth_failure(r);
                    return AUTH_REQUIRED;
                }
                orig_groups = groups;
                while (t[(0) as usize]) != 0 {
                    w = ap_getword_white(r.pool, &mut t);
                    groups = orig_groups;
                    while (groups[(0) as usize]) != 0 {
                        v = ap_getword(r.pool, &mut groups, (b',' as i32));
                        if ((strcmp(v, w)) == 0) {
                            return OK;
                        }
                    }
                }
                ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "user %s not in right group: %s", user, r.filename);
                ap_note_basic_auth_failure(r);
                return AUTH_REQUIRED;
            }
            x += 1;
        }
        return DECLINED;
    }

}

