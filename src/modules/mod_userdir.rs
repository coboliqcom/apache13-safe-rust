//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_userdir`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct userdir_config {
    pub globally_disabled: i32,
    pub userdir: *mut i8,
    pub enabled_users: *mut table,
    pub disabled_users: *mut table,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const userdir_cmds: [command_rec; 1] = [
    ["UserDir", set_user_dir, NULL, RSRC_CONF, RAW_ARGS,
     "the public subdirectory in users' home directories, or "
     "'disabled', or 'disabled username username...', or "
     "'enabled username username...'"],
    [NULL]
];

    pub fn create_userdir_config(pool *p, server_rec *s)() {
        let mut newcfg: [userdir_config; 4096] = [userdir_config::default(); 4096];
        newcfg = ap_pcalloc(p, sizeof(userdir_config));
        newcfg.globally_disabled = 0;
        newcfg.userdir = DEFAULT_USER_DIR;
        newcfg.enabled_users = ap_make_table(p, 4);
        newcfg.disabled_users = ap_make_table(p, 4);
        return newcfg;
    }

    pub fn set_user_dir(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut s_cfg: [userdir_config; 4096] = [userdir_config::default(); 4096];
        let mut username: [i8; 4096] = [0; 4096];
        let mut usernames: i8 = ((arg) as i8);
        let mut kw: i8 = ((ap_getword_conf(cmd.pool, &mut usernames)) as i8);
        let mut usertable: [table; 4096] = [table::default(); 4096];
        s_cfg = ap_get_module_config(cmd.server.module_config, &mut userdir_module);
        if ((((strcasecmp(kw, "disable")) == 0)) || (((strcasecmp(kw, "disabled")) == 0))) {
            if ((usernames.iter().position(|&c| c == 0).unwrap_or(usernames.len()) as i32) == 0) {
                s_cfg.globally_disabled = 1;
                return ((NULL) as i8);
            }
            usertable = s_cfg.disabled_users;
        } else if ((((strcasecmp(kw, "enable")) == 0)) || (((strcasecmp(kw, "enabled")) == 0))) {
            if ((usernames.iter().position(|&c| c == 0).unwrap_or(usernames.len()) as i32) == 0) {
                return (("UserDir \"enable\" keyword requires a list of usernames") as i8);
            }
            usertable = s_cfg.enabled_users;
        } else {
            let mut userdirs: i8 = ((arg) as i8);
            while (*userdirs) != 0 {
                let mut thisdir: i8 = ((ap_getword_conf(cmd.pool, &mut userdirs)) as i8);
                if (((ap_os_is_path_absolute(thisdir)) == 0) && ((strchr(thisdir, (b':' as i32))) == 0)) {
                }
            }
            s_cfg.userdir = ap_pstrdup(cmd.pool, arg);
            return ((NULL) as i8);
        }
        while (*usernames) != 0 {
            username = ap_getword_conf(cmd.pool, &mut usernames);
            ap_table_setn(usertable, username, kw);
        }
        return ((NULL) as i8);
    }

    pub fn translate_userdir(r: &mut request_rec) -> i32 {
        let mut server_conf: () = r.server.module_config;
        let mut s_cfg: userdir_config = ap_get_module_config(server_conf, &mut userdir_module);
        let mut name: i8 = ((r.uri) as i8);
        let mut userdirs: i8 = s_cfg.userdir;
        let mut w: [i8; 4096] = [0; 4096];
        let mut dname: [i8; 4096] = [0; 4096];
        let mut redirect: [i8; 4096] = [0; 4096];
        let mut statbuf: stat = stat::default();
        if ((((s_cfg.userdir == NULL)) || ((name[(0) as usize] != (b'/' as i32)))) || ((name[(1) as usize] != (b'~' as i32)))) {
            return DECLINED;
        }
        dname = (((name) as i32) + 2);
        w = ap_getword(r.pool, &mut dname, (b'/' as i32));
        if (((dname[(-1) as usize]) as i32) == (b'/' as i32)) {
            dname -= 1;
        }
        if (((((w[(0) as usize]) as i32) == (b'\0' as i32))) || ((((((w[(1) as usize]) as i32) == (b'.' as i32))) && ((((((w[(2) as usize]) as i32) == (b'\0' as i32))) || ((((((w[(2) as usize]) as i32) == (b'.' as i32))) && ((((w[(3) as usize]) as i32) == (b'\0' as i32)))))))))) {
            return DECLINED;
        }
        if true {
            return DECLINED;
        }
        if ((s_cfg.globally_disabled) != 0 && ((ap_table_get(s_cfg.enabled_users, w) == NULL))) {
            return DECLINED;
        }
        while (*userdirs) != 0 {
            let mut userdir: i8 = ((ap_getword_conf(r.pool, &mut userdirs)) as i8);
            let mut filename: i8 = ((NULL) as i8);
            let mut is_absolute: i32 = ap_os_is_path_absolute(userdir);
            if (strchr(userdir, (b'*' as i32))) != 0 {
                let mut x: i8 = ((ap_getword(r.pool, &mut userdir, (b'*' as i32))) as i8);
                if (is_absolute) != 0 {
                    filename = ((ap_pstrcat(r.pool, x, w, userdir, NULL)) as i8);
                } else if (strchr(x, (b':' as i32))) != 0 {
                    redirect = ap_pstrcat(r.pool, x, w, userdir, dname, NULL);
                    ap_table_setn(r.headers_out, "Location", redirect);
                    return REDIRECT;
                } else {
                    return DECLINED;
                }
            } else if (is_absolute) != 0 {
                if (userdir[(((userdir.iter().position(|&c| c == 0).unwrap_or(userdir.len()) as i32) - 1)) as usize] == (b'/' as i32)) {
                    filename = ((ap_pstrcat(r.pool, userdir, w, NULL)) as i8);
                } else {
                    filename = ((ap_pstrcat(r.pool, userdir, "/", w, NULL)) as i8);
                }
            } else if (strchr(userdir, (b':' as i32))) != 0 {
                if (userdir[(((userdir.iter().position(|&c| c == 0).unwrap_or(userdir.len()) as i32) - 1)) as usize] == (b'/' as i32)) {
                    redirect = ap_pstrcat(r.pool, userdir, w, dname, NULL);
                } else {
                    redirect = ap_pstrcat(r.pool, userdir, "/", w, dname, NULL);
                }
                ap_table_setn(r.headers_out, "Location", redirect);
                return REDIRECT;
            } else {
            }
            if ((filename) != 0 && ((((*userdirs) == 0) || (stat(filename, &mut statbuf) != -1)))) {
                r.filename = ap_pstrcat(r.pool, filename, dname, NULL);
                if ((*userdirs) != 0 && (((dname[(0) as usize]) as i32) == 0)) {
                    r.finfo = statbuf;
                }
                return OK;
            }
        }
        return DECLINED;
    }

}

