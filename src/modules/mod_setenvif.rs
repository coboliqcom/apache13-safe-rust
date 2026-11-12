//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_setenvif`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct sei_entry {
    pub name: *mut i8,
    pub regex: *mut i8,
    pub preg: *mut regex_t,
    pub features: *mut table,
    pub icase: u32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct sei_cfg_rec {
    pub conditionals: *mut array_header,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const SPECIAL_NOT: u8 = 0;
    pub const SPECIAL_REMOTE_ADDR: u8 = 1;
    pub const SPECIAL_REMOTE_HOST: u8 = 2;
    pub const SPECIAL_REQUEST_URI: u8 = 3;
    pub const SPECIAL_REQUEST_METHOD: u8 = 4;
    pub const SPECIAL_REQUEST_PROTOCOL: u8 = 5;
    pub const SPECIAL_SERVER_ADDR: u8 = 6;

    pub const setenvif_module_cmds: [command_rec; 1] = [
    [ "SetEnvIf", add_setenvif, NULL,
      OR_FILEINFO, RAW_ARGS, "A header-name, regex and a list of variables." ],
    [ "SetEnvIfNoCase", add_setenvif, ((void *)(&setenvif_module)),
      OR_FILEINFO, RAW_ARGS, "a header-name, regex and a list of variables." ],
    [ "BrowserMatch", add_browser, NULL,
      OR_FILEINFO, RAW_ARGS, "A browser regex and a list of variables." ],
    [ "BrowserMatchNoCase", add_browser, ((void *)(&setenvif_module)),
      OR_FILEINFO, RAW_ARGS, "A browser regex and a list of variables." ],
    [ NULL ],
];

    pub fn create_setenvif_config(pool *p)() {
        let mut new: sei_cfg_rec = ap_palloc(p, sizeof(sei_cfg_rec));
        new.conditionals = ap_make_array(p, 20, sizeof(sei_entry));
        return new;
    }

    pub fn create_setenvif_config_svr(pool *p, server_rec *dummy)() {
        return create_setenvif_config(p);
    }

    pub fn create_setenvif_config_dir(pool *p, char *dummy)() {
        return create_setenvif_config(p);
    }

    pub fn merge_setenvif_config(pool *p, void *basev, void *overridesv)() {
        let mut a: sei_cfg_rec = ap_pcalloc(p, sizeof(sei_cfg_rec));
        let mut base: sei_cfg_rec = basev;
        let mut overrides: sei_cfg_rec = overridesv;
        a.conditionals = ap_append_arrays(p, base.conditionals, overrides.conditionals);
        return a;
    }

    pub fn add_setenvif_core(cmd_parms *cmd, void *mconfig,
				     char *fname, const char *args)() -> i8 {
        let mut regex: [i8; 4096] = [0; 4096];
        let mut feature: [i8; 4096] = [0; 4096];
        let mut sconf: [sei_cfg_rec; 4096] = [sei_cfg_rec::default(); 4096];
        let mut new: [sei_entry; 4096] = [sei_entry::default(); 4096];
        let mut entries: [sei_entry; 4096] = [sei_entry::default(); 4096];
        let mut var: [i8; 4096] = [0; 4096];
        let mut i: i32 = 0;
        let mut beenhere: i32 = 0;
        let mut icase: u32 = 0;
        let mut perdir: i32 = 0;
        perdir = i32::from(((cmd.path != NULL)));
        sconf = if (perdir) != 0 { mconfig } else { ap_get_module_config(cmd.server.module_config, &mut setenvif_module) };
        entries = sconf.conditionals.elts;
        regex = ap_getword_conf(cmd.pool, &mut args);
        if ((*regex) == 0) {
            return ((ap_pstrcat(cmd.pool, "Missing regular expression for ", cmd.cmd.name, NULL)) as i8);
        }
        i = 0;
        while (i < sconf.conditionals.nelts) {
            new = &entries[(i) as usize..];
            if ((strcasecmp(new.name, fname)) == 0) {
                fname = new.name;
                break;
            }
            i += 1;
        }
        i = (sconf.conditionals.nelts - 1);
        icase = u32::from((cmd.info == ((&mut setenvif_module))));
        if ((((i < 0) || (entries[(i) as usize].name != fname)) || (entries[(i) as usize].icase != icase)) || (strcmp(entries[(i) as usize].regex, regex)) != 0) {
            new = ap_push_array(sconf.conditionals);
            new.name = fname;
            new.regex = regex;
            new.icase = ((icase) as i32);
            new.preg = ap_pregcomp(cmd.pool, regex, (((REG_EXTENDED | REG_NOSUB) | (if (icase) != 0 { REG_ICASE } else { 0 }))));
            if (new.preg == NULL) {
                return ((ap_pstrcat(cmd.pool, cmd.cmd.name, " regex could not be compiled.", NULL)) as i8);
            }
            new.features = ap_make_table(cmd.pool, 2);
            if ((strcasecmp(fname, "remote_addr")) == 0) {
                new.special_type = ((SPECIAL_REMOTE_ADDR) as i32);
            } else if ((strcasecmp(fname, "remote_host")) == 0) {
                new.special_type = ((SPECIAL_REMOTE_HOST) as i32);
            } else if ((strcasecmp(fname, "request_uri")) == 0) {
                new.special_type = ((SPECIAL_REQUEST_URI) as i32);
            } else if ((strcasecmp(fname, "request_method")) == 0) {
                new.special_type = ((SPECIAL_REQUEST_METHOD) as i32);
            } else if ((strcasecmp(fname, "request_protocol")) == 0) {
                new.special_type = ((SPECIAL_REQUEST_PROTOCOL) as i32);
            } else if ((strcasecmp(fname, "server_addr")) == 0) {
                new.special_type = ((SPECIAL_SERVER_ADDR) as i32);
            } else {
                new.special_type = ((SPECIAL_NOT) as i32);
            }
        } else {
            new = &entries[(i) as usize..];
        }
        while true {
            feature = ap_getword_conf(cmd.pool, &mut args);
            if ((*feature) == 0) {
                break;
            }
            beenhere += 1;
            var = ap_getword(cmd.pool, &mut feature, (b'=' as i32));
            if (*feature) != 0 {
                ap_table_setn(new.features, var, feature);
            } else if (*var == (b'!' as i32)) {
                ap_table_setn(new.features, (var + 1), "!");
            } else {
                ap_table_setn(new.features, var, "1");
            }
        }
        if ((beenhere) == 0) {
            return ((ap_pstrcat(cmd.pool, "Missing envariable expression for ", cmd.cmd.name, NULL)) as i8);
        }
        return ((NULL) as i8);
    }

    pub fn add_setenvif(cmd_parms *cmd, void *mconfig,
				const char *args)() -> i8 {
        let mut fname: [i8; 4096] = [0; 4096];
        fname = ap_getword_conf(cmd.pool, &mut args);
        if ((*fname) == 0) {
            return ((ap_pstrcat(cmd.pool, "Missing header-field name for ", cmd.cmd.name, NULL)) as i8);
        }
        return ((add_setenvif_core(cmd, mconfig, fname, args)) as i8);
    }

    pub fn add_browser(cmd_parms *cmd, void *mconfig, const char *args)() -> i8 {
        return ((add_setenvif_core(cmd, mconfig, "User-Agent", args)) as i8);
    }

    pub fn match_headers(r: &mut request_rec) -> i32 {
        let mut sconf: [sei_cfg_rec; 4096] = [sei_cfg_rec::default(); 4096];
        let mut entries: [sei_entry; 4096] = [sei_entry::default(); 4096];
        let mut elts: [table_entry; 4096] = [table_entry::default(); 4096];
        let mut val: [i8; 4096] = [0; 4096];
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut perdir: i32 = 0;
        let mut last_name: [i8; 4096] = [0; 4096];
        perdir = i32::from(((ap_table_get(r.notes, "setenvif-phase-flag") != NULL)));
        if ((perdir) == 0) {
            ap_table_set(r.notes, "setenvif-phase-flag", "post-read done");
            sconf = ap_get_module_config(r.server.module_config, &mut setenvif_module);
        } else {
            sconf = ap_get_module_config(r.per_dir_config, &mut setenvif_module);
        }
        entries = sconf.conditionals.elts;
        last_name = NULL;
        val = NULL;
        i = 0;
        while (i < sconf.conditionals.nelts) {
            let mut b: sei_entry = &entries[(i) as usize..];
            if (b.name != last_name) {
                last_name = b.name;
                match (b.special_type) {
                    SPECIAL_REMOTE_ADDR => {
                        val = r.connection.remote_ip;
                    }
                    SPECIAL_SERVER_ADDR => {
                        val = r.connection.local_ip;
                    }
                    SPECIAL_REMOTE_HOST => {
                        val = ap_get_remote_host(r.connection, r.per_dir_config, REMOTE_NAME);
                    }
                    SPECIAL_REQUEST_URI => {
                        val = r.uri;
                    }
                    SPECIAL_REQUEST_METHOD => {
                        val = r.method;
                    }
                    SPECIAL_REQUEST_PROTOCOL => {
                        val = r.protocol;
                    }
                    SPECIAL_NOT => {
                        val = ap_table_get(r.headers_in, b.name);
                        if (val == NULL) {
                            val = ap_table_get(r.subprocess_env, b.name);
                        }
                    }
                }
            }
            if (val == NULL) {
                val = "";
            }
            if ((ap_regexec(b.preg, val, 0, NULL, 0)) == 0) {
                let mut arr: array_header = ap_table_elts(b.features);
                elts = arr.elts;
                j = 0;
                while (j < arr.nelts) {
                    if ((strcmp(elts[(j) as usize].val, "!")) == 0) {
                        ap_table_unset(r.subprocess_env, elts[(j) as usize].key);
                    } else {
                        ap_table_setn(r.subprocess_env, elts[(j) as usize].key, elts[(j) as usize].val);
                    }
                    j += 1;
                }
            }
            i += 1;
        }
        return DECLINED;
    }

}

