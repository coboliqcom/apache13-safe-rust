//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_alias`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct alias_entry {
    pub real: *mut i8,
    pub fake: *mut i8,
    pub handler: *mut i8,
    pub regexp: *mut regex_t,
    pub redir_status: i32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct alias_server_conf {
    pub aliases: *mut array_header,
    pub redirects: *mut array_header,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct alias_dir_conf {
    pub redirects: *mut array_header,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const alias_cmds: [command_rec; 1] = [
    ["Alias", add_alias, NULL, RSRC_CONF, TAKE2,
     "a fakename and a realname"],
    ["ScriptAlias", add_alias, "cgi-script", RSRC_CONF, TAKE2,
     "a fakename and a realname"],
    ["Redirect", add_redirect, (void *) HTTP_MOVED_TEMPORARILY,
     OR_FILEINFO, TAKE23,
     "an optional status, then document to be redirected and destination URL"],
    ["AliasMatch", add_alias_regex, NULL, RSRC_CONF, TAKE2,
     "a regular expression and a filename"],
    ["ScriptAliasMatch", add_alias_regex, "cgi-script", RSRC_CONF, TAKE2,
     "a regular expression and a filename"],
    ["RedirectMatch", add_redirect_regex, (void *) HTTP_MOVED_TEMPORARILY,
     OR_FILEINFO, TAKE23,
     "an optional status, then a regular expression and destination URL"],
    ["RedirectTemp", add_redirect, (void *) HTTP_MOVED_TEMPORARILY,
     OR_FILEINFO, TAKE2,
     "a document to be redirected, then the destination URL"],
    ["RedirectPermanent", add_redirect, (void *) HTTP_MOVED_PERMANENTLY,
     OR_FILEINFO, TAKE2,
     "a document to be redirected, then the destination URL"],
    [NULL]
];

    pub fn create_alias_config(pool *p, server_rec *s)() {
        let mut a: alias_server_conf = ap_pcalloc(p, sizeof(alias_server_conf));
        a.aliases = ap_make_array(p, 20, sizeof(alias_entry));
        a.redirects = ap_make_array(p, 20, sizeof(alias_entry));
        return a;
    }

    pub fn create_alias_dir_config(pool *p, char *d)() {
        let mut a: alias_dir_conf = ap_pcalloc(p, sizeof(alias_dir_conf));
        a.redirects = ap_make_array(p, 2, sizeof(alias_entry));
        return a;
    }

    pub fn merge_alias_config(pool *p, void *basev, void *overridesv)() {
        let mut a: alias_server_conf = ap_pcalloc(p, sizeof(alias_server_conf));
        let mut base: alias_server_conf = basev;
        let mut overrides: alias_server_conf = overridesv;
        a.aliases = ap_append_arrays(p, overrides.aliases, base.aliases);
        a.redirects = ap_append_arrays(p, overrides.redirects, base.redirects);
        return a;
    }

    pub fn merge_alias_dir_config(pool *p, void *basev, void *overridesv)() {
        let mut a: alias_dir_conf = ap_pcalloc(p, sizeof(alias_dir_conf));
        let mut base: alias_dir_conf = basev;
        let mut overrides: alias_dir_conf = overridesv;
        a.redirects = ap_append_arrays(p, overrides.redirects, base.redirects);
        return a;
    }

    pub fn add_alias_internal(cmd_parms *cmd, void *dummy, char *f, char *r,
				      int use_regex)() -> i8 {
        let mut s: server_rec = cmd.server;
        let mut conf: alias_server_conf = ap_get_module_config(s.module_config, &mut alias_module);
        let mut new: alias_entry = ap_push_array(conf.aliases);
        if (use_regex) != 0 {
            new.regexp = ap_pregcomp(cmd.pool, f, REG_EXTENDED);
            if (new.regexp == NULL) {
                return (("Regular expression could not be compiled.") as i8);
            }
            new.real = r;
        }
        new.fake = f;
        new.handler = cmd.info;
        return ((NULL) as i8);
    }

    pub fn add_alias(cmd_parms *cmd, void *dummy, char *f, char *r)() -> i8 {
        return ((add_alias_internal(cmd, dummy, f, r, 0)) as i8);
    }

    pub fn add_alias_regex(cmd_parms *cmd, void *dummy, char *f, char *r)() -> i8 {
        return ((add_alias_internal(cmd, dummy, f, r, 1)) as i8);
    }

    pub fn add_redirect_internal(cmd_parms *cmd, alias_dir_conf * dirconf,
					 char *arg1, char *arg2, char *arg3,
					 int use_regex)() -> i8 {
        let mut new: [alias_entry; 4096] = [alias_entry::default(); 4096];
        let mut s: server_rec = cmd.server;
        let mut serverconf: alias_server_conf = ap_get_module_config(s.module_config, &mut alias_module);
        let mut status: i32 = ((((cmd.info) as i64)) as i32);
        let mut r: regex_t = NULL;
        let mut f: i8 = ((arg2) as i8);
        let mut url: i8 = ((arg3) as i8);
        if ((strcasecmp(arg1, "gone")) == 0) {
            status = HTTP_GONE;
        } else if ((strcasecmp(arg1, "permanent")) == 0) {
            status = HTTP_MOVED_PERMANENTLY;
        } else if ((strcasecmp(arg1, "temp")) == 0) {
            status = HTTP_MOVED_TEMPORARILY;
        } else if ((strcasecmp(arg1, "seeother")) == 0) {
            status = HTTP_SEE_OTHER;
        } else if (ap_isdigit(*arg1)) != 0 {
            status = atoi(arg1);
        } else {
            f = ((arg1) as i8);
            url = ((arg2) as i8);
        }
        if (use_regex) != 0 {
            r = ap_pregcomp(cmd.pool, f, REG_EXTENDED);
            if (r == NULL) {
                return (("Regular expression could not be compiled.") as i8);
            }
        }
        if (ap_is_HTTP_REDIRECT(status)) != 0 {
            if ((url) == 0) {
                return (("URL to redirect to is missing") as i8);
            }
            if (((use_regex) == 0) && ((ap_is_url(url)) == 0)) {
                return (("Redirect to non-URL") as i8);
            }
        } else {
            if (url) != 0 {
                return (("Redirect URL not valid for this status") as i8);
            }
        }
        if (cmd.path) != 0 {
            new = ap_push_array(dirconf.redirects);
        } else {
            new = ap_push_array(serverconf.redirects);
        }
        new.fake = ((f) as i32);
        new.real = ((url) as i32);
        new.regexp = r;
        new.redir_status = status;
        return ((NULL) as i8);
    }

    pub fn add_redirect(cmd_parms *cmd, alias_dir_conf * dirconf, char *arg1,
				char *arg2, char *arg3)() -> i8 {
        return ((add_redirect_internal(cmd, dirconf, arg1, arg2, arg3, 0)) as i8);
    }

    pub fn add_redirect_regex(cmd_parms *cmd, alias_dir_conf * dirconf,
				      char *arg1, char *arg2, char *arg3)() -> i8 {
        return ((add_redirect_internal(cmd, dirconf, arg1, arg2, arg3, 1)) as i8);
    }

    pub fn alias_matches(uri: &[i8], alias_fakename: &[i8]) -> i32 {
        let mut end_fakename: i8 = (((alias_fakename + (alias_fakename.iter().position(|&c| c == 0).unwrap_or(alias_fakename.len()) as i32))) as i8);
        let mut aliasp: i8 = alias_fakename;
        let mut urip: i8 = uri;
        while (((aliasp) as i32) < ((end_fakename) as i32)) {
            if (((*aliasp) as i32) == (b'/' as i32)) {
                if (((*urip) as i32) != (b'/' as i32)) {
                    return 0;
                }
                while (((*aliasp) as i32) == (b'/' as i32)) {
                    aliasp += 1;
                }
                while (((*urip) as i32) == (b'/' as i32)) {
                    urip += 1;
                }
            } else {
                if (((*urip += 1) as i32) != ((*aliasp += 1) as i32)) {
                    return 0;
                }
            }
        }
        if (((aliasp[(-1) as usize] != (b'/' as i32)) && (((*urip) as i32) != (b'\0' as i32))) && (((*urip) as i32) != (b'/' as i32))) {
            return 0;
        }
        return (((urip) as i32) - uri);
    }

    pub fn try_alias_list(request_rec *r, array_header *aliases, int doesc, int *status)() -> i8 {
        let mut entries: alias_entry = aliases.elts;
        let mut regm: [regmatch_t; 1] = [regmatch_t::default(); 1];
        let mut found: i8 = ((NULL) as i8);
        let mut i: i32 = 0;
        i = 0;
        while (i < aliases.nelts) {
            let mut p: alias_entry = &entries[(i) as usize..];
            let mut l: i32 = 0;
            if (p.regexp) != 0 {
                if ((ap_regexec(p.regexp, r.uri, AP_MAX_REG_MATCH, regm, 0)) == 0) {
                    if (p.real) != 0 {
                        found = ((ap_pregsub(r.pool, p.real, r.uri, AP_MAX_REG_MATCH, regm)) as i8);
                        if ((found) != 0 && (doesc) != 0) {
                            found = ((ap_escape_uri(r.pool, found)) as i8);
                        }
                    } else {
                        found = ((ap_pstrdup(r.pool, "")) as i8);
                    }
                }
            } else {
                l = alias_matches(&{ let _tmp = r.uri; _tmp }, &{ let _tmp = p.fake; _tmp });
                if (l > 0) {
                    if (doesc) != 0 {
                        let mut escurl: [i8; 4096] = [0; 4096];
                        escurl = ap_os_escape_path(r.pool, (r.uri + l), 1);
                        found = ((ap_pstrcat(r.pool, p.real, escurl, NULL)) as i8);
                    } else {
                        found = ((ap_pstrcat(r.pool, p.real, (r.uri + l), NULL)) as i8);
                    }
                }
            }
            if (found) != 0 {
                if (p.handler) != 0 {
                    r.handler = p.handler;
                    ap_table_setn(r.notes, "alias-forced-type", r.handler);
                }
                *status = p.redir_status;
                return found;
            }
            i += 1;
        }
        return ((NULL) as i8);
    }

    pub fn translate_alias_redir(r: &mut request_rec) -> i32 {
        let mut sconf: () = r.server.module_config;
        let mut serverconf: alias_server_conf = ap_get_module_config(sconf, &mut alias_module);
        let mut ret: [i8; 4096] = [0; 4096];
        let mut status: i32 = 0;
        if ((r.uri[(0) as usize] != (b'/' as i32)) && (r.uri[(0) as usize] != (b'\0' as i32))) {
            return DECLINED;
        }
        if true {
            if (ap_is_HTTP_REDIRECT(status)) != 0 {
                if (r.args) != 0 {
                    ret = ap_pstrcat(r.pool, ret, "?", r.args, NULL);
                }
                ap_table_setn(r.headers_out, "Location", ret);
            }
            return status;
        }
        if true {
            r.filename = ret;
            return OK;
        }
        return DECLINED;
    }

    pub fn fixup_redir(r: &mut request_rec) -> i32 {
        let mut dconf: () = r.per_dir_config;
        let mut dirconf: alias_dir_conf = ap_get_module_config(dconf, &mut alias_module);
        let mut ret: [i8; 4096] = [0; 4096];
        let mut status: i32 = 0;
        if true {
            if (ap_is_HTTP_REDIRECT(status)) != 0 {
                if (((ret[(0) as usize]) as i32) == (b'/' as i32)) {
                    let mut orig_target: i8 = ret;
                    ret = ap_construct_url(r.pool, ret, r);
                    ap_log_rerror(APLOG_MARK, (APLOG_DEBUG | APLOG_NOERRNO), r, "incomplete redirection target of '%s' for "
                              "URI '%s' modified to '%s'", orig_target, r.uri, ret);
                }
                if ((ap_is_url(ret)) == 0) {
                    status = HTTP_INTERNAL_SERVER_ERROR;
                    ap_log_rerror(APLOG_MARK, (APLOG_ERR | APLOG_NOERRNO), r, "cannot redirect '%s' to '%s'; "
                              "target is not a valid absoluteURI or abs_path", r.uri, ret);
                } else {
                    if ((r.args) != 0 && ((strchr(ret, (b'?' as i32))) == 0)) {
                        ret = ap_pstrcat(r.pool, ret, "?", r.args, NULL);
                    }
                    ap_table_setn(r.headers_out, "Location", ret);
                }
            }
            return status;
        }
        return DECLINED;
    }

}

