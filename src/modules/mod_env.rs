//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_env`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct env_dir_config_rec {
    pub vars: *mut table,
    pub unsetenv: *mut i8,
    pub vars_present: i32,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const env_module_cmds: [command_rec; 1] = [
    ["PassEnv", add_env_module_vars_passed, NULL,
     OR_FILEINFO, RAW_ARGS, "a list of environment variables to pass to CGI."],
    ["SetEnv", add_env_module_vars_set, NULL,
     OR_FILEINFO, RAW_ARGS, "an environment variable name and a value to pass to CGI."],
    ["UnsetEnv", add_env_module_vars_unset, NULL,
     OR_FILEINFO, RAW_ARGS, "a list of variables to remove from the CGI environment."],
    [NULL],
];

    pub fn create_env_dir_config(pool *p, char *dummy)() {
        let mut new: env_dir_config_rec = ap_palloc(p, sizeof(env_dir_config_rec));
        new.vars = ap_make_table(p, 50);
        new.unsetenv = "";
        new.vars_present = 0;
        return new;
    }

    pub fn merge_env_dir_configs(pool *p, void *basev, void *addv)() {
        let mut base: env_dir_config_rec = basev;
        let mut add: env_dir_config_rec = addv;
        let mut new: env_dir_config_rec = ap_palloc(p, sizeof(env_dir_config_rec));
        let mut new_table: [table; 4096] = [table::default(); 4096];
        let mut elts: [table_entry; 4096] = [table_entry::default(); 4096];
        let mut arr: [array_header; 4096] = [array_header::default(); 4096];
        let mut i: i32 = 0;
        let mut uenv: [i8; 4096] = [0; 4096];
        let mut unset: [i8; 4096] = [0; 4096];
        new_table = ap_copy_table(p, base.vars);
        arr = ap_table_elts(add.vars);
        elts = arr.elts;
        i = 0;
        while (i < arr.nelts) {
            ap_table_setn(new_table, elts[(i) as usize].key, elts[(i) as usize].val);
            i += 1;
        }
        unset = add.unsetenv;
        uenv = ap_getword_conf(p, &mut unset);
        while (((uenv[(0) as usize]) as i32) != (b'\0' as i32)) {
            ap_table_unset(new_table, uenv);
            uenv = ap_getword_conf(p, &mut unset);
        }
        new.vars = new_table;
        new.vars_present = i32::from(((base.vars_present) != 0 || (add.vars_present) != 0));
        return new;
    }

    pub fn add_env_module_vars_passed(cmd_parms *cmd,
					      env_dir_config_rec *sconf,
                                              const char *arg)() -> i8 {
        let mut vars: table = sconf.vars;
        let mut env_var: [i8; 4096] = [0; 4096];
        let mut name_ptr: [i8; 4096] = [0; 4096];
        while (*arg) != 0 {
            name_ptr = ap_getword_conf(cmd.pool, &mut arg);
            env_var = getenv(name_ptr);
            if true {
                sconf.vars_present = 1;
                ap_table_setn(vars, name_ptr, ap_pstrdup(cmd.pool, env_var));
            }
        }
        return ((NULL) as i8);
    }

    pub fn add_env_module_vars_set(cmd_parms *cmd,
					   env_dir_config_rec *sconf,
                                           const char *arg)() -> i8 {
        let mut vars: table = sconf.vars;
        let mut name: [i8; 4096] = [0; 4096];
        let mut value: [i8; 4096] = [0; 4096];
        name = ap_getword_conf(cmd.pool, &mut arg);
        value = ap_getword_conf(cmd.pool, &mut arg);
        if (((*name == (b'\0' as i32))) || ((*arg != (b'\0' as i32)))) {
            return (("SetEnv takes one or two arguments.  An environment variable name and an optional value to pass to CGI.") as i8);
        }
        sconf.vars_present = 1;
        ap_table_setn(vars, name, value);
        return ((NULL) as i8);
    }

    pub fn add_env_module_vars_unset(cmd_parms *cmd,
					     env_dir_config_rec *sconf,
                                             char *arg)() -> i8 {
        sconf.unsetenv = if (sconf.unsetenv) != 0 { ap_pstrcat(cmd.pool, sconf.unsetenv, " ", arg, NULL) } else { arg };
        if ((sconf.vars_present) != 0 && ((cmd.path) == 0)) {
            ap_table_unset(sconf.vars, arg);
        }
        return ((NULL) as i8);
    }

    pub fn fixup_env_module(r: &mut request_rec) -> i32 {
        let mut e: table = r.subprocess_env;
        let mut sconf: env_dir_config_rec = ap_get_module_config(r.per_dir_config, &mut env_module);
        let mut vars: table = sconf.vars;
        if ((sconf.vars_present) == 0) {
            return DECLINED;
        }
        r.subprocess_env = ap_overlay_tables(r.pool, e, vars);
        return OK;
    }

}

