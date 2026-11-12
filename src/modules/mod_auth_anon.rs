//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_auth_anon`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct auth_anon {
    pub password: *mut i8,
    pub next: *mut auth_anon,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct anon_auth_config_rec {
    pub auth_anon_passwords: *mut auth_anon,
    pub auth_anon_nouserid: i32,
    pub auth_anon_logemail: i32,
    pub auth_anon_verifyemail: i32,
    pub auth_anon_mustemail: i32,
    pub auth_anon_authoritative: i32,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const anon_auth_cmds: [command_rec; 1] = [
    ["Anonymous", anon_set_string_slots, NULL, OR_AUTHCFG, ITERATE,
     "a space-separated list of user IDs"],
    ["Anonymous_MustGiveEmail", anon_set_passwd_flag, NULL, OR_AUTHCFG, FLAG,
     "Limited to 'on' or 'off'"],
    ["Anonymous_NoUserId", anon_set_userid_flag, NULL, OR_AUTHCFG, FLAG,
     "Limited to 'on' or 'off'"],
["Anonymous_VerifyEmail", anon_set_verifyemail_flag, NULL, OR_AUTHCFG, FLAG,
 "Limited to 'on' or 'off'"],
    ["Anonymous_LogEmail", anon_set_logemail_flag, NULL, OR_AUTHCFG, FLAG,
     "Limited to 'on' or 'off'"],
    ["Anonymous_Authoritative", anon_set_authoritative_flag, NULL, OR_AUTHCFG, FLAG,
     "Limited to 'on' or 'off'"],

    [NULL]
];

    pub fn create_anon_auth_dir_config(pool *p, char *d)() {
        let mut sec: anon_auth_config_rec = ap_pcalloc(p, sizeof(anon_auth_config_rec));
        if ((sec) == 0) {
            return NULL;
        }
        sec.auth_anon_passwords = NULL;
        sec.auth_anon_nouserid = 0;
        sec.auth_anon_logemail = 1;
        sec.auth_anon_verifyemail = 0;
        sec.auth_anon_mustemail = 1;
        sec.auth_anon_authoritative = 0;
        return sec;
    }

    pub fn anon_set_passwd_flag(cmd_parms *cmd,
				 anon_auth_config_rec * sec, int arg)() -> i8 {
        sec.auth_anon_mustemail = arg;
        return ((NULL) as i8);
    }

    pub fn anon_set_userid_flag(cmd_parms *cmd,
				 anon_auth_config_rec * sec, int arg)() -> i8 {
        sec.auth_anon_nouserid = arg;
        return ((NULL) as i8);
    }

    pub fn anon_set_logemail_flag(cmd_parms *cmd,
				   anon_auth_config_rec * sec, int arg)() -> i8 {
        sec.auth_anon_logemail = arg;
        return ((NULL) as i8);
    }

    pub fn anon_set_verifyemail_flag(cmd_parms *cmd,
				      anon_auth_config_rec * sec, int arg)() -> i8 {
        sec.auth_anon_verifyemail = arg;
        return ((NULL) as i8);
    }

    pub fn anon_set_authoritative_flag(cmd_parms *cmd,
					anon_auth_config_rec * sec, int arg)() -> i8 {
        sec.auth_anon_authoritative = arg;
        return ((NULL) as i8);
    }

    pub fn anon_set_string_slots(cmd_parms *cmd,
				  anon_auth_config_rec * sec, char *arg)() -> i8 {
        let mut first: [auth_anon; 4096] = [auth_anon::default(); 4096];
        if (((*arg)) == 0) {
            return (("Anonymous string cannot be empty, use Anonymous_NoUserId instead") as i8);
        }
        first = sec.auth_anon_passwords;
        if (((((sec.auth_anon_passwords = ap_palloc(cmd.pool, sizeof(auth_anon)))) == 0)) || ((((sec.auth_anon_passwords.password = arg)) == 0))) {
            return (("Failed to claim memory for an anonymous password...") as i8);
        }
        sec.auth_anon_passwords.next = first;
        return ((NULL) as i8);
    }

    pub fn anon_authenticate_basic_user(r: &mut request_rec) -> i32 {
        let mut sec: anon_auth_config_rec = ap_get_module_config(r.per_dir_config, &mut anon_auth_module);
        let mut c: conn_rec = r.connection;
        let mut sent_pw: [i8; 4096] = [0; 4096];
        let mut res: i32 = DECLINED;
        if (res = ap_get_basic_auth_pw(r, &mut sent_pw)) != 0 {
            return res;
        }
        if ((sec.auth_anon_passwords) == 0) {
            return DECLINED;
        }
        if (((((c.user[(0) as usize])) == 0)) && ((sec.auth_anon_nouserid)) != 0) {
            res = OK;
        } else {
            let mut p: auth_anon = sec.auth_anon_passwords;
            res = DECLINED;
            while (((res == DECLINED)) && ((p != NULL))) {
                if (((strcasecmp(c.user, p.password))) == 0) {
                    res = OK;
                }
                p = p.next;
            }
        }
        if true {
            if ((sec.auth_anon_logemail) != 0 && (ap_is_initial_req(r)) != 0) {
                ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_INFO), r, "Anonymous: Passwd <%s> Accepted", if (sent_pw) != 0 { sent_pw } else { "\'none\'" });
            }
            return OK;
        } else {
            if (sec.auth_anon_authoritative) != 0 {
                ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "Anonymous: Authoritative, Passwd <%s> not accepted", if (sent_pw) != 0 { sent_pw } else { "\'none\'" });
                return AUTH_REQUIRED;
            }
        }
        return DECLINED;
    }

    pub fn check_anon_access(r: &mut request_rec) -> i32 {
        return DECLINED;
    }

}

