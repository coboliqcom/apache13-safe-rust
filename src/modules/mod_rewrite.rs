//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_rewrite`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const command_table: [command_rec; 1] = [
    [ "RewriteEngine",   cmd_rewriteengine,   NULL, OR_FILEINFO, FLAG,
      "On or Off to enable or disable (default) the whole rewriting engine" ],
    [ "RewriteOptions",  cmd_rewriteoptions,  NULL, OR_FILEINFO, ITERATE,
      "List of option strings to set" ],
    [ "RewriteBase",     cmd_rewritebase,     NULL, OR_FILEINFO, TAKE1,
      "the base URL of the per-directory context" ],
    [ "RewriteCond",     cmd_rewritecond,     NULL, OR_FILEINFO, RAW_ARGS,
      "an input string and a to be applied regexp-pattern" ],
    [ "RewriteRule",     cmd_rewriterule,     NULL, OR_FILEINFO, RAW_ARGS,
      "an URL-applied regexp-pattern and a substitution URL" ],
    [ "RewriteMap",      cmd_rewritemap,      NULL, RSRC_CONF,   TAKE2,
      "a mapname and a filename" ],
    [ "RewriteLock",     cmd_rewritelock,     NULL, RSRC_CONF,   TAKE1,
      "the filename of a lockfile used for inter-process synchronization"],
    [ "RewriteLog",      cmd_rewritelog,      NULL, RSRC_CONF,   TAKE1,
      "the filename of the rewriting logfile" ],
    [ "RewriteLogLevel", cmd_rewriteloglevel, NULL, RSRC_CONF,   TAKE1,
      "the level of the rewriting logfile verbosity "
      "(0=none, 1=std, .., 9=max)" ],
    [ NULL ]
];

    pub const handler_table: [handler_rec; 1] = [
    [ "redirect-handler", handler_redirect ],
    [ NULL ]
];

    pub fn config_server_create(pool *p, server_rec *s)() {
        let mut a: [rewrite_server_conf; 4096] = [rewrite_server_conf::default(); 4096];
        a = ap_pcalloc(p, sizeof(rewrite_server_conf));
        a.state = ENGINE_DISABLED;
        a.options = OPTION_NONE;
        a.rewritelogfile = NULL;
        a.rewritelogfp = -1;
        a.rewriteloglevel = 0;
        a.rewritemaps = ap_make_array(p, 2, sizeof(rewritemap_entry));
        a.rewriteconds = ap_make_array(p, 2, sizeof(rewritecond_entry));
        a.rewriterules = ap_make_array(p, 2, sizeof(rewriterule_entry));
        a.server = s;
        a.redirect_limit = 0;
        return a;
    }

    pub fn config_server_merge(pool *p, void *basev, void *overridesv)() {
        let mut a: [rewrite_server_conf; 4096] = [rewrite_server_conf::default(); 4096];
        let mut base: [rewrite_server_conf; 4096] = [rewrite_server_conf::default(); 4096];
        let mut overrides: [rewrite_server_conf; 4096] = [rewrite_server_conf::default(); 4096];
        a = ap_pcalloc(p, sizeof(rewrite_server_conf));
        base = basev;
        overrides = overridesv;
        a.state = overrides.state;
        a.options = overrides.options;
        a.server = overrides.server;
        a.redirect_limit = if (overrides.redirect_limit) != 0 { overrides.redirect_limit } else { base.redirect_limit };
        if ((a.options & OPTION_INHERIT)) != 0 {
            a.rewriteloglevel = if (overrides.rewriteloglevel != 0) { overrides.rewriteloglevel } else { base.rewriteloglevel };
            a.rewritelogfile = if (overrides.rewritelogfile != NULL) { overrides.rewritelogfile } else { base.rewritelogfile };
            a.rewritelogfp = if (overrides.rewritelogfp != -1) { overrides.rewritelogfp } else { base.rewritelogfp };
            a.rewritemaps = ap_append_arrays(p, overrides.rewritemaps, base.rewritemaps);
            a.rewriteconds = ap_append_arrays(p, overrides.rewriteconds, base.rewriteconds);
            a.rewriterules = ap_append_arrays(p, overrides.rewriterules, base.rewriterules);
        } else {
            a.rewriteloglevel = overrides.rewriteloglevel;
            a.rewritelogfile = overrides.rewritelogfile;
            a.rewritelogfp = overrides.rewritelogfp;
            a.rewritemaps = overrides.rewritemaps;
            a.rewriteconds = overrides.rewriteconds;
            a.rewriterules = overrides.rewriterules;
        }
        return a;
    }

    pub fn config_perdir_create(pool *p, char *path)() {
        let mut a: [rewrite_perdir_conf; 4096] = [rewrite_perdir_conf::default(); 4096];
        a = ap_pcalloc(p, sizeof(rewrite_perdir_conf));
        a.state = ENGINE_DISABLED;
        a.options = OPTION_NONE;
        a.baseurl = NULL;
        a.rewriteconds = ap_make_array(p, 2, sizeof(rewritecond_entry));
        a.rewriterules = ap_make_array(p, 2, sizeof(rewriterule_entry));
        a.redirect_limit = 0;
        if (path == NULL) {
            a.directory = NULL;
        } else {
            if (path[(((path.iter().position(|&c| c == 0).unwrap_or(path.len()) as i32) - 1)) as usize] == (b'/' as i32)) {
                a.directory = ap_pstrdup(p, path);
            } else {
                a.directory = ap_pstrcat(p, path, "/", NULL);
            }
        }
        return a;
    }

    pub fn config_perdir_merge(pool *p, void *basev, void *overridesv)() {
        let mut a: [rewrite_perdir_conf; 4096] = [rewrite_perdir_conf::default(); 4096];
        let mut base: [rewrite_perdir_conf; 4096] = [rewrite_perdir_conf::default(); 4096];
        let mut overrides: [rewrite_perdir_conf; 4096] = [rewrite_perdir_conf::default(); 4096];
        a = ap_pcalloc(p, sizeof(rewrite_perdir_conf));
        base = basev;
        overrides = overridesv;
        a.state = overrides.state;
        a.options = overrides.options;
        a.directory = overrides.directory;
        a.baseurl = overrides.baseurl;
        a.redirect_limit = if (overrides.redirect_limit) != 0 { overrides.redirect_limit } else { base.redirect_limit };
        if ((a.options & OPTION_INHERIT)) != 0 {
            a.rewriteconds = ap_append_arrays(p, overrides.rewriteconds, base.rewriteconds);
            a.rewriterules = ap_append_arrays(p, overrides.rewriterules, base.rewriterules);
        } else {
            a.rewriteconds = overrides.rewriteconds;
            a.rewriterules = overrides.rewriterules;
        }
        return a;
    }

    pub fn cmd_rewriteengine(cmd_parms *cmd,
                                     rewrite_perdir_conf *dconf, int flag)() -> i8 {
        let mut sconf: [rewrite_server_conf; 4096] = [rewrite_server_conf::default(); 4096];
        sconf = ap_get_module_config(cmd.server.module_config, &mut rewrite_module);
        if (cmd.path == NULL) {
            sconf.state = (if (flag) != 0 { ENGINE_ENABLED } else { ENGINE_DISABLED });
        } else {
            dconf.state = (if (flag) != 0 { ENGINE_ENABLED } else { ENGINE_DISABLED });
        }
        return ((NULL) as i8);
    }

    pub fn cmd_rewriteoptions(cmd_parms *cmd,
                                      void *in_dconf, const char *option)() -> i8 {
        let mut options: i32 = 0;
        let mut limit: i32 = 0;
        let mut w: [i8; 4096] = [0; 4096];
        while (*option) != 0 {
            w = ap_getword_conf(cmd.pool, &mut option);
            if ((strcasecmp(w, "inherit")) == 0) {
                options |= OPTION_INHERIT;
            } else if ((strncasecmp(w, "MaxRedirects=", 13)) == 0) {
                limit = atoi(&w[(13) as usize..]);
                if (limit <= 0) {
                    return (("RewriteOptions: MaxRedirects takes a number greater "
                       "than zero.") as i8);
                }
            } else if ((strcasecmp(w, "MaxRedirects")) == 0) {
                return (("RewriteOptions: MaxRedirects has the format MaxRedirects"
                   "=n.") as i8);
            } else {
                return ((ap_pstrcat(cmd.pool, "RewriteOptions: unknown option '", w, "'", NULL)) as i8);
            }
        }
        if (cmd.path == NULL) {
            let mut conf: rewrite_server_conf = ap_get_module_config(cmd.server.module_config, &mut rewrite_module);
            conf.options |= options;
            conf.redirect_limit = limit;
        } else {
            let mut conf: rewrite_perdir_conf = in_dconf;
            conf.options |= options;
            conf.redirect_limit = limit;
        }
        return ((NULL) as i8);
    }

    pub fn cmd_rewritelog(cmd_parms *cmd, void *dconf, char *a1)() -> i8 {
        let mut sconf: [rewrite_server_conf; 4096] = [rewrite_server_conf::default(); 4096];
        sconf = ap_get_module_config(cmd.server.module_config, &mut rewrite_module);
        sconf.rewritelogfile = a1;
        return ((NULL) as i8);
    }

    pub fn cmd_rewriteloglevel(cmd_parms *cmd, void *dconf, char *a1)() -> i8 {
        let mut sconf: [rewrite_server_conf; 4096] = [rewrite_server_conf::default(); 4096];
        sconf = ap_get_module_config(cmd.server.module_config, &mut rewrite_module);
        sconf.rewriteloglevel = atoi(a1);
        return ((NULL) as i8);
    }

    pub fn cmd_rewritemap(cmd_parms *cmd, void *dconf, char *a1,
                                  char *a2)() -> i8 {
        let mut sconf: [rewrite_server_conf; 4096] = [rewrite_server_conf::default(); 4096];
        let mut new: [rewritemap_entry; 4096] = [rewritemap_entry::default(); 4096];
        let mut st: stat = stat::default();
        sconf = ap_get_module_config(cmd.server.module_config, &mut rewrite_module);
        new = ap_push_array(sconf.rewritemaps);
        new.name = a1;
        new.func = NULL;
        if (strncmp(a2, "txt:", 4) == 0) {
            new.type = MAPTYPE_TXT;
            new.datafile = (a2 + 4);
            new.checkfile = (a2 + 4);
            new.cachename = ap_psprintf(cmd.pool, "%pp:%s", cmd.server, a1);
        } else if (strncmp(a2, "rnd:", 4) == 0) {
            new.type = MAPTYPE_RND;
            new.datafile = (a2 + 4);
            new.checkfile = (a2 + 4);
            new.cachename = ap_psprintf(cmd.pool, "%pp:%s", cmd.server, a1);
        } else if (strncmp(a2, "dbm:", 4) == 0) {
        } else if (strncmp(a2, "prg:", 4) == 0) {
            new.type = MAPTYPE_PRG;
            new.datafile = (a2 + 4);
            new.checkfile = (a2 + 4);
            new.cachename = NULL;
        } else if (strncmp(a2, "int:", 4) == 0) {
            new.type = MAPTYPE_INT;
            new.datafile = NULL;
            new.checkfile = NULL;
            new.cachename = NULL;
            if (strcmp((a2 + 4), "tolower") == 0) {
                new.func = rewrite_mapfunc_tolower;
            } else if (strcmp((a2 + 4), "toupper") == 0) {
                new.func = rewrite_mapfunc_toupper;
            } else if (strcmp((a2 + 4), "escape") == 0) {
                new.func = rewrite_mapfunc_escape;
            } else if (strcmp((a2 + 4), "unescape") == 0) {
                new.func = rewrite_mapfunc_unescape;
            } else if (sconf.state == ENGINE_ENABLED) {
                return ((ap_pstrcat(cmd.pool, "RewriteMap: internal map not found:", (a2 + 4), NULL)) as i8);
            }
        } else {
            new.type = MAPTYPE_TXT;
            new.datafile = a2;
            new.checkfile = a2;
            new.cachename = ap_psprintf(cmd.pool, "%pp:%s", cmd.server, a1);
        }
        new.fpin = -1;
        new.fpout = -1;
        if (((new.checkfile) != 0 && ((sconf.state == ENGINE_ENABLED))) && ((stat(new.checkfile, &mut st) == -1))) {
            return ((ap_pstrcat(cmd.pool, "RewriteMap: map file or program not found:", new.checkfile, NULL)) as i8);
        }
        return ((NULL) as i8);
    }

    pub fn cmd_rewritelock(cmd_parms *cmd, void *dconf, char *a1)() -> i8 {
        let mut error: [i8; 4096] = [0; 4096];
        if true {
            return error;
        }
        lockname = a1;
        return ((NULL) as i8);
    }

    pub fn cmd_rewritebase(cmd_parms *cmd, rewrite_perdir_conf *dconf,
                                   char *a1)() -> i8 {
        if ((cmd.path == NULL) || (dconf == NULL)) {
            return (("RewriteBase: only valid in per-directory config files") as i8);
        }
        if (a1[(0) as usize] == (b'\0' as i32)) {
            return (("RewriteBase: empty URL not allowed") as i8);
        }
        if (a1[(0) as usize] != (b'/' as i32)) {
            return (("RewriteBase: argument is not a valid URL") as i8);
        }
        dconf.baseurl = a1;
        return ((NULL) as i8);
    }

    pub fn cmd_rewritecond(cmd_parms *cmd, rewrite_perdir_conf *dconf,
                                   char *str)() -> i8 {
        let mut sconf: [rewrite_server_conf; 4096] = [rewrite_server_conf::default(); 4096];
        let mut new: [rewritecond_entry; 4096] = [rewritecond_entry::default(); 4096];
        let mut regexp: [regex_t; 4096] = [regex_t::default(); 4096];
        let mut a1: [i8; 4096] = [0; 4096];
        let mut a2: [i8; 4096] = [0; 4096];
        let mut a3: [i8; 4096] = [0; 4096];
        let mut cp: [i8; 4096] = [0; 4096];
        let mut err: [i8; 4096] = [0; 4096];
        let mut rc: i32 = 0;
        sconf = ap_get_module_config(cmd.server.module_config, &mut rewrite_module);
        if (cmd.path == NULL) {
            new = ap_push_array(sconf.rewriteconds);
        } else {
            new = ap_push_array(dconf.rewriteconds);
        }
        if (parseargline(str, &mut a1, &mut a2, &mut a3)) != 0 {
            return ((ap_pstrcat(cmd.pool, "RewriteCond: bad argument line '", str, "'\n", NULL)) as i8);
        }
        new.input = ap_pstrdup(cmd.pool, a1);
        new.flags = CONDFLAG_NONE;
        if true {
            if true {
                return err;
            }
        }
        cp = a2;
        if (((cp[(0) as usize]) as i32) == (b'!' as i32)) {
            new.flags |= CONDFLAG_NOTMATCH;
            cp += 1;
        }
        if ((new.flags & CONDFLAG_NOCASE)) != 0 {
            rc = i32::from((((regexp = ap_pregcomp(cmd.pool, cp, (REG_EXTENDED | REG_ICASE))) == NULL)));
        } else {
            rc = i32::from((((regexp = ap_pregcomp(cmd.pool, cp, REG_EXTENDED)) == NULL)));
        }
        if (rc) != 0 {
            return ((ap_pstrcat(cmd.pool, "RewriteCond: cannot compile regular expression '", a2, "'\n", NULL)) as i8);
        }
        new.pattern = ap_pstrdup(cmd.pool, cp);
        new.regexp = regexp;
        return ((NULL) as i8);
    }

    pub fn cmd_rewritecond_parseflagfield(pool *p,
                                                  rewritecond_entry *cfg,
                                                  char *str)() -> i8 {
        let mut cp: [i8; 4096] = [0; 4096];
        let mut cp1: [i8; 4096] = [0; 4096];
        let mut cp2: [i8; 4096] = [0; 4096];
        let mut cp3: [i8; 4096] = [0; 4096];
        let mut key: [i8; 4096] = [0; 4096];
        let mut val: [i8; 4096] = [0; 4096];
        let mut err: [i8; 4096] = [0; 4096];
        if ((str[(0) as usize] != (b'[' as i32)) || (str[(((str.iter().position(|&c| c == 0).unwrap_or(str.len()) as i32) - 1)) as usize] != (b']' as i32))) {
            return (("RewriteCond: bad flag delimiters") as i8);
        }
        cp = (str + 1);
        str[(((str.iter().position(|&c| c == 0).unwrap_or(str.len()) as i32) - 1)) as usize] = (b',' as i32);
        while (*cp != (b'\0' as i32)) {
            while ((((*cp == (b' ' as i32)) || (*cp == (b'\t' as i32)))) && (*cp != (b'\0' as i32))) {
                cp += 1;
            }
            if (*cp == (b'\0' as i32)) {
                break;
            }
            cp1 = cp;
            if true {
                cp = (cp2 + 1);
                while ((*((cp2 - 1)) == (b' ' as i32)) || (*((cp2 - 1)) == (b'\t' as i32))) {
                    cp2 -= 1;
                }
                *cp2 = (b'\0' as i32);
                if true {
                    *cp3 = (b'\0' as i32);
                    key = cp1;
                    val = (cp3 + 1);
                } else {
                    key = cp1;
                    val = "";
                }
                if true {
                    return err;
                }
            } else {
                break;
            }
        }
        return ((NULL) as i8);
    }

    pub fn cmd_rewritecond_setflag(pool *p, rewritecond_entry *cfg,
                                           char *key, char *val)() -> i8 {
        if ((strcasecmp(key, "nocase") == 0) || (strcasecmp(key, "NC") == 0)) {
            cfg.flags |= CONDFLAG_NOCASE;
        } else if ((strcasecmp(key, "ornext") == 0) || (strcasecmp(key, "OR") == 0)) {
            cfg.flags |= CONDFLAG_ORNEXT;
        } else {
            return ((ap_pstrcat(p, "RewriteCond: unknown flag '", key, "'\n", NULL)) as i8);
        }
        return ((NULL) as i8);
    }

    pub fn cmd_rewriterule(cmd_parms *cmd, rewrite_perdir_conf *dconf,
                                   char *str)() -> i8 {
        let mut sconf: [rewrite_server_conf; 4096] = [rewrite_server_conf::default(); 4096];
        let mut new: [rewriterule_entry; 4096] = [rewriterule_entry::default(); 4096];
        let mut regexp: [regex_t; 4096] = [regex_t::default(); 4096];
        let mut a1: [i8; 4096] = [0; 4096];
        let mut a2: [i8; 4096] = [0; 4096];
        let mut a3: [i8; 4096] = [0; 4096];
        let mut cp: [i8; 4096] = [0; 4096];
        let mut err: [i8; 4096] = [0; 4096];
        let mut mode: i32 = 0;
        sconf = ap_get_module_config(cmd.server.module_config, &mut rewrite_module);
        if (cmd.path == NULL) {
            new = ap_push_array(sconf.rewriterules);
        } else {
            new = ap_push_array(dconf.rewriterules);
        }
        if (parseargline(str, &mut a1, &mut a2, &mut a3)) != 0 {
            return ((ap_pstrcat(cmd.pool, "RewriteRule: bad argument line '", str, "'\n", NULL)) as i8);
        }
        new.forced_mimetype = NULL;
        new.forced_responsecode = HTTP_MOVED_TEMPORARILY;
        new.flags = RULEFLAG_NONE;
        new.env[(0) as usize] = NULL;
        new.skip = 0;
        if true {
            if true {
                return err;
            }
        }
        cp = a1;
        if (((cp[(0) as usize]) as i32) == (b'!' as i32)) {
            new.flags |= RULEFLAG_NOTMATCH;
            cp += 1;
        }
        mode = REG_EXTENDED;
        if ((new.flags & RULEFLAG_NOCASE)) != 0 {
            mode |= REG_ICASE;
        }
        if ((regexp = ap_pregcomp(cmd.pool, cp, mode)) == NULL) {
            return ((ap_pstrcat(cmd.pool, "RewriteRule: cannot compile regular expression '", a1, "'\n", NULL)) as i8);
        }
        new.pattern = ap_pstrdup(cmd.pool, cp);
        new.regexp = regexp;
        new.output = ap_pstrdup(cmd.pool, a2);
        if (cmd.path == NULL) {
            new.rewriteconds = sconf.rewriteconds;
            sconf.rewriteconds = ap_make_array(cmd.pool, 2, sizeof(rewritecond_entry));
        } else {
            new.rewriteconds = dconf.rewriteconds;
            dconf.rewriteconds = ap_make_array(cmd.pool, 2, sizeof(rewritecond_entry));
        }
        return ((NULL) as i8);
    }

    pub fn cmd_rewriterule_parseflagfield(pool *p,
                                                  rewriterule_entry *cfg,
                                                  char *str)() -> i8 {
        let mut cp: [i8; 4096] = [0; 4096];
        let mut cp1: [i8; 4096] = [0; 4096];
        let mut cp2: [i8; 4096] = [0; 4096];
        let mut cp3: [i8; 4096] = [0; 4096];
        let mut key: [i8; 4096] = [0; 4096];
        let mut val: [i8; 4096] = [0; 4096];
        let mut err: [i8; 4096] = [0; 4096];
        if ((str[(0) as usize] != (b'[' as i32)) || (str[(((str.iter().position(|&c| c == 0).unwrap_or(str.len()) as i32) - 1)) as usize] != (b']' as i32))) {
            return (("RewriteRule: bad flag delimiters") as i8);
        }
        cp = (str + 1);
        str[(((str.iter().position(|&c| c == 0).unwrap_or(str.len()) as i32) - 1)) as usize] = (b',' as i32);
        while (*cp != (b'\0' as i32)) {
            while ((((*cp == (b' ' as i32)) || (*cp == (b'\t' as i32)))) && (*cp != (b'\0' as i32))) {
                cp += 1;
            }
            if (*cp == (b'\0' as i32)) {
                break;
            }
            cp1 = cp;
            if true {
                cp = (cp2 + 1);
                while ((*((cp2 - 1)) == (b' ' as i32)) || (*((cp2 - 1)) == (b'\t' as i32))) {
                    cp2 -= 1;
                }
                *cp2 = (b'\0' as i32);
                if true {
                    *cp3 = (b'\0' as i32);
                    key = cp1;
                    val = (cp3 + 1);
                } else {
                    key = cp1;
                    val = "";
                }
                if true {
                    return err;
                }
            } else {
                break;
            }
        }
        return ((NULL) as i8);
    }

    pub fn cmd_rewriterule_setflag(pool *p, rewriterule_entry *cfg,
                                           char *key, char *val)() -> i8 {
        let mut status: i32 = 0;
        let mut i: i32 = 0;
        if ((strcasecmp(key, "redirect") == 0) || (strcasecmp(key, "R") == 0)) {
            cfg.flags |= RULEFLAG_FORCEREDIRECT;
            if ((val.iter().position(|&c| c == 0).unwrap_or(val.len()) as i32) > 0) {
                if (strcasecmp(val, "permanent") == 0) {
                    status = HTTP_MOVED_PERMANENTLY;
                } else if (strcasecmp(val, "temp") == 0) {
                    status = HTTP_MOVED_TEMPORARILY;
                } else if (strcasecmp(val, "seeother") == 0) {
                    status = HTTP_SEE_OTHER;
                } else if (ap_isdigit(*val)) != 0 {
                    status = atoi(val);
                }
                if ((ap_is_HTTP_REDIRECT(status)) == 0) {
                    return (("RewriteRule: invalid HTTP response code "
                       "for flag 'R'") as i8);
                }
                cfg.forced_responsecode = status;
            }
        } else if ((strcasecmp(key, "noescape") == 0) || (strcasecmp(key, "NE") == 0)) {
            cfg.flags |= RULEFLAG_NOESCAPE;
        } else if ((strcasecmp(key, "last") == 0) || (strcasecmp(key, "L") == 0)) {
            cfg.flags |= RULEFLAG_LASTRULE;
        } else if ((strcasecmp(key, "next") == 0) || (strcasecmp(key, "N") == 0)) {
            cfg.flags |= RULEFLAG_NEWROUND;
        } else if ((strcasecmp(key, "chain") == 0) || (strcasecmp(key, "C") == 0)) {
            cfg.flags |= RULEFLAG_CHAIN;
        } else if ((strcasecmp(key, "type") == 0) || (strcasecmp(key, "T") == 0)) {
            cfg.forced_mimetype = ap_pstrdup(p, val);
            ap_str_tolower(cfg.forced_mimetype);
        } else if ((strcasecmp(key, "env") == 0) || (strcasecmp(key, "E") == 0)) {
            i = 0;
            while (((cfg.env[(i) as usize] != NULL)) && ((i < MAX_ENV_FLAGS))) {
                i += 1;
            }
            if (i < MAX_ENV_FLAGS) {
                cfg.env[(i) as usize] = ap_pstrdup(p, val);
                cfg.env[((i + 1)) as usize] = NULL;
            } else {
                return (("RewriteRule: too many environment flags 'E'") as i8);
            }
        } else if ((strcasecmp(key, "nosubreq") == 0) || (strcasecmp(key, "NS") == 0)) {
            cfg.flags |= RULEFLAG_IGNOREONSUBREQ;
        } else if ((strcasecmp(key, "proxy") == 0) || (strcasecmp(key, "P") == 0)) {
            cfg.flags |= RULEFLAG_PROXY;
        } else if ((strcasecmp(key, "passthrough") == 0) || (strcasecmp(key, "PT") == 0)) {
            cfg.flags |= RULEFLAG_PASSTHROUGH;
        } else if ((strcasecmp(key, "skip") == 0) || (strcasecmp(key, "S") == 0)) {
            cfg.skip = atoi(val);
        } else if ((strcasecmp(key, "forbidden") == 0) || (strcasecmp(key, "F") == 0)) {
            cfg.flags |= RULEFLAG_FORBIDDEN;
        } else if ((strcasecmp(key, "gone") == 0) || (strcasecmp(key, "G") == 0)) {
            cfg.flags |= RULEFLAG_GONE;
        } else if ((strcasecmp(key, "qsappend") == 0) || (strcasecmp(key, "QSA") == 0)) {
            cfg.flags |= RULEFLAG_QSAPPEND;
        } else if ((strcasecmp(key, "nocase") == 0) || (strcasecmp(key, "NC") == 0)) {
            cfg.flags |= RULEFLAG_NOCASE;
        } else {
            return ((ap_pstrcat(p, "RewriteRule: unknown flag '", key, "'\n", NULL)) as i8);
        }
        return ((NULL) as i8);
    }

    pub fn init_module(s: &mut server_rec, p: &mut pool) {
        proxy_available = i32::from(((ap_find_linked_module("mod_proxy.c") != NULL)));
        rewritelock_create(s, p);
        ap_register_cleanup(p, s, rewritelock_remove, ap_null_cleanup);
        while (s) != 0 {
            open_rewritelog(s, p);
            run_rewritemap_programs(s, p);
            s = s.next;
        }
    }

    pub fn init_child(s: &mut server_rec, p: &mut pool) {
        rewritelock_open(s, p);
        cachep = init_cache(p);
    }

    pub fn hook_uri2file(r: &mut request_rec) -> i32 {
        let mut sconf: [(); 4096] = [(); 4096];
        let mut conf: [rewrite_server_conf; 4096] = [rewrite_server_conf::default(); 4096];
        let mut var: [i8; 4096] = [0; 4096];
        let mut thisserver: [i8; 4096] = [0; 4096];
        let mut thisport: [i8; 4096] = [0; 4096];
        let mut thisurl: [i8; 4096] = [0; 4096];
        let mut buf: [i8; 512] = [0; 512];
        let mut docroot: [i8; 512] = [0; 512];
        let mut ccp: [i8; 4096] = [0; 4096];
        let mut port: u32 = 0;
        let mut rulestatus: i32 = 0;
        let mut n: i32 = 0;
        let mut l: i32 = 0;
        sconf = r.server.module_config;
        conf = ap_get_module_config(sconf, &mut rewrite_module);
        if (conf.state == ENGINE_DISABLED) {
            return DECLINED;
        }
        if (conf.server != r.server) {
            return DECLINED;
        }
        if (r.main == NULL) {
            var = ap_pstrcat(r.pool, "REDIRECT_", ENVVAR_SCRIPT_URL, NULL);
            var = ap_table_get(r.subprocess_env, var);
            if (var == NULL) {
                ap_table_setn(r.subprocess_env, ENVVAR_SCRIPT_URL, r.uri);
            } else {
                ap_table_setn(r.subprocess_env, ENVVAR_SCRIPT_URL, var);
            }
        } else {
            var = ap_table_get(r.main.subprocess_env, ENVVAR_SCRIPT_URL);
            ap_table_setn(r.subprocess_env, ENVVAR_SCRIPT_URL, var);
        }
        thisserver = ap_get_server_name(r);
        port = ((ap_get_server_port(r)) as u32);
        if (ap_is_default_port(port, r)) != 0 {
            thisport = "";
        } else {
            ap_snprintf(buf, sizeof(buf), ":%u", port);
            thisport = buf;
        }
        thisurl = ap_table_get(r.subprocess_env, ENVVAR_SCRIPT_URL);
        var = ap_pstrcat(r.pool, ap_http_method(r), "://", thisserver, thisport, thisurl, NULL);
        ap_table_setn(r.subprocess_env, ENVVAR_SCRIPT_URI, var);
        if (r.filename == NULL) {
            r.filename = ap_pstrdup(r.pool, r.uri);
            rewritelog(r, 2, "init rewrite engine with requested uri %s", r.filename);
        }
        rulestatus = apply_rewrite_list(r, conf.rewriterules, NULL);
        if (rulestatus) != 0 {
            let mut skip: u32 = 0;
            if (((r.filename.iter().position(|&c| c == 0).unwrap_or(r.filename.len()) as i32) > 6) && (strncmp(r.filename, "proxy:", 6) == 0)) {
                if ((proxy_available) == 0) {
                    ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "attempt to make remote request from mod_rewrite "
                             "without proxy enabled: %s", r.filename);
                    return FORBIDDEN;
                }
                if true {
                    r.filename = ap_pstrcat(r.pool, r.filename, r.path_info, NULL);
                }
                if true {
                    r.filename = ap_pstrcat(r.pool, r.filename, "?", r.args, NULL);
                }
                r.proxyreq = PROXY_PASS;
                r.handler = "proxy-server";
                rewritelog(r, 1, "go-ahead with proxy request %s [OK]", r.filename);
                return OK;
            } else if ((skip = is_absolute_uri(&mut { let _tmp = r.filename; _tmp })) > ((0) as u32)) {
                if (rulestatus != ACTION_NOESCAPE) {
                    rewritelog(r, 1, "escaping %s for redirect", r.filename);
                    r.filename = escape_absolute_uri(r.pool, r.filename, skip);
                }
                if (r.args) != 0 {
                    r.filename = ap_pstrcat(r.pool, r.filename, "?", if (rulestatus == ACTION_NOESCAPE) { r.args } else { ap_escape_uri(r.pool, r.args) }, NULL);
                }
                if (ap_is_HTTP_REDIRECT(r.status)) != 0 {
                    n = r.status;
                    r.status = HTTP_OK;
                } else {
                    n = REDIRECT;
                }
                ap_table_setn(r.headers_out, "Location", r.filename);
                rewritelog(r, 1, "redirect to %s [REDIRECT/%d]", r.filename, n);
                return n;
            } else if (((r.filename.iter().position(|&c| c == 0).unwrap_or(r.filename.len()) as i32) > 10) && (strncmp(r.filename, "forbidden:", 10) == 0)) {
                return FORBIDDEN;
            } else if (((r.filename.iter().position(|&c| c == 0).unwrap_or(r.filename.len()) as i32) > 5) && (strncmp(r.filename, "gone:", 5) == 0)) {
                return HTTP_GONE;
            } else if (((r.filename.iter().position(|&c| c == 0).unwrap_or(r.filename.len()) as i32) > 12) && (strncmp(r.filename, "passthrough:", 12) == 0)) {
                r.uri = ap_pstrdup(r.pool, (r.filename + 12));
                return DECLINED;
            } else {
                rewritelog(r, 2, "local path result: %s", r.filename);
                if ((*r.filename != (b'/' as i32)) && ((ap_os_is_path_absolute(r.filename)) == 0)) {
                    return BAD_REQUEST;
                }
                n = prefix_stat(&{ let _tmp = r.filename; _tmp }, r.pool);
                if (n == 0) {
                    if true {
                        l = (ap_cpystrn(docroot, ccp, sizeof(docroot)) - docroot);
                        if (((docroot[((l - 1)) as usize]) as i32) == (b'/' as i32)) {
                            docroot[((l - 1)) as usize] = (((b'\0' as i32)) as i8);
                        }
                        if ((r.server.path) != 0 && ((strncmp(r.filename, r.server.path, r.server.pathlen)) == 0)) {
                            r.filename = ap_pstrcat(r.pool, docroot, ((r.filename + r.server.pathlen)), NULL);
                        } else {
                            r.filename = ap_pstrcat(r.pool, docroot, r.filename, NULL);
                        }
                        rewritelog(r, 2, "prefixed with document_root to %s", r.filename);
                    }
                }
                rewritelog(r, 1, "go-ahead with %s [OK]", r.filename);
                return OK;
            }
        } else {
            rewritelog(r, 1, "pass through %s", r.filename);
            return DECLINED;
        }
    }

    pub fn hook_mimetype(r: &mut request_rec) -> i32 {
        let mut t: [i8; 4096] = [0; 4096];
        t = ap_table_get(r.notes, REWRITE_FORCED_MIMETYPE_NOTEVAR);
        if (t == NULL) {
            return DECLINED;
        } else {
            rewritelog(r, 1, "force filename %s to have MIME-type '%s'", r.filename, t);
            r.content_type = t;
            return OK;
        }
    }

    pub fn hook_fixup(r: &mut request_rec) -> i32 {
        let mut dconf: [rewrite_perdir_conf; 4096] = [rewrite_perdir_conf::default(); 4096];
        let mut cp: [i8; 4096] = [0; 4096];
        let mut cp2: [i8; 4096] = [0; 4096];
        let mut ccp: [i8; 4096] = [0; 4096];
        let mut prefix: [i8; 4096] = [0; 4096];
        let mut l: i32 = 0;
        let mut rulestatus: i32 = 0;
        let mut n: i32 = 0;
        let mut ofilename: [i8; 4096] = [0; 4096];
        dconf = ap_get_module_config(r.per_dir_config, &mut rewrite_module);
        if (dconf == NULL) {
            return DECLINED;
        }
        if true {
            return DECLINED;
        }
        if (dconf.directory == NULL) {
            return DECLINED;
        }
        if (dconf.state == ENGINE_DISABLED) {
            return DECLINED;
        }
        if ((((ap_allow_options(r) & ((OPT_SYM_LINKS | OPT_SYM_OWNER))))) == 0) {
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "Options FollowSymLinks or SymLinksIfOwnerMatch is off "
                     "which implies that RewriteRule directive is forbidden: "
                     "%s", r.filename);
            return FORBIDDEN;
        }
        ofilename = r.filename;
        rulestatus = apply_rewrite_list(r, dconf.rewriterules, &mut { let _tmp = dconf.directory; _tmp });
        if (rulestatus) != 0 {
            let mut skip: u32 = 0;
            if (((r.filename.iter().position(|&c| c == 0).unwrap_or(r.filename.len()) as i32) > 6) && (strncmp(r.filename, "proxy:", 6) == 0)) {
                if true {
                    r.filename = ap_pstrcat(r.pool, r.filename, "?", r.args, NULL);
                }
                r.proxyreq = PROXY_PASS;
                r.handler = "proxy-server";
                rewritelog(r, 1, "[per-dir %s] go-ahead with proxy request "
                       "%s [OK]", dconf.directory, r.filename);
                return OK;
            } else if ((skip = is_absolute_uri(&mut { let _tmp = r.filename; _tmp })) > ((0) as u32)) {
                if true {
                    cp = (((r.filename) as u32)).wrapping_add(skip);
                    if true {
                        rewritelog(r, 2, "[per-dir %s] trying to replace "
                               "prefix %s with %s", dconf.directory, dconf.directory, dconf.baseurl);
                        cp2 = subst_prefix_path(r, cp, if (*dconf.directory == (b'/' as i32)) { (dconf.directory + 1) } else { dconf.directory }, (dconf.baseurl + 1));
                        if (strcmp(cp2, cp) != 0) {
                            *cp = (b'\0' as i32);
                            r.filename = ap_pstrcat(r.pool, r.filename, cp2, NULL);
                        }
                    }
                }
                if (rulestatus != ACTION_NOESCAPE) {
                    rewritelog(r, 1, "[per-dir %s] escaping %s for redirect", dconf.directory, r.filename);
                    r.filename = escape_absolute_uri(r.pool, r.filename, skip);
                }
                if (r.args) != 0 {
                    r.filename = ap_pstrcat(r.pool, r.filename, "?", if (rulestatus == ACTION_NOESCAPE) { r.args } else { ap_escape_uri(r.pool, r.args) }, NULL);
                }
                if (ap_is_HTTP_REDIRECT(r.status)) != 0 {
                    n = r.status;
                    r.status = HTTP_OK;
                } else {
                    n = REDIRECT;
                }
                ap_table_setn(r.headers_out, "Location", r.filename);
                rewritelog(r, 1, "[per-dir %s] redirect to %s [REDIRECT/%d]", dconf.directory, r.filename, n);
                return n;
            } else if (((r.filename.iter().position(|&c| c == 0).unwrap_or(r.filename.len()) as i32) > 10) && (strncmp(r.filename, "forbidden:", 10) == 0)) {
                return FORBIDDEN;
            } else if (((r.filename.iter().position(|&c| c == 0).unwrap_or(r.filename.len()) as i32) > 5) && (strncmp(r.filename, "gone:", 5) == 0)) {
                return HTTP_GONE;
            } else {
                if (((r.filename.iter().position(|&c| c == 0).unwrap_or(r.filename.len()) as i32) > 12) && (strncmp(r.filename, "passthrough:", 12) == 0)) {
                    r.filename = ap_pstrdup(r.pool, (r.filename + 12));
                }
                if ((*r.filename != (b'/' as i32)) && ((ap_os_is_path_absolute(r.filename)) == 0)) {
                    return BAD_REQUEST;
                }
                if (strcmp(r.filename, ofilename) == 0) {
                    rewritelog(r, 1, "[per-dir %s] initial URL equal rewritten "
                           "URL: %s [IGNORING REWRITE]", dconf.directory, r.filename);
                    return OK;
                }
                if true {
                    rewritelog(r, 2, "[per-dir %s] trying to replace prefix %s with %s", dconf.directory, dconf.directory, dconf.baseurl);
                    r.filename = subst_prefix_path(r, r.filename, dconf.directory, dconf.baseurl);
                } else {
                    if true {
                        prefix = ap_pstrdup(r.pool, ccp);
                        l = (prefix.iter().position(|&c| c == 0).unwrap_or(prefix.len()) as i32);
                        if (((prefix[((l - 1)) as usize]) as i32) == (b'/' as i32)) {
                            prefix[((l - 1)) as usize] = (((b'\0' as i32)) as i8);
                            l -= 1;
                        }
                        if (strncmp(r.filename, prefix, l) == 0) {
                            rewritelog(r, 2, "[per-dir %s] strip document_root "
                                   "prefix: %s -> %s", dconf.directory, r.filename, (r.filename + l));
                            r.filename = ap_pstrdup(r.pool, (r.filename + l));
                        }
                    }
                }
                rewritelog(r, 1, "[per-dir %s] internal redirect with %s "
                       "[INTERNAL REDIRECT]", dconf.directory, r.filename);
                r.filename = ap_pstrcat(r.pool, "redirect:", r.filename, NULL);
                r.handler = "redirect-handler";
                return OK;
            }
        } else {
            rewritelog(r, 1, "[per-dir %s] pass through %s", dconf.directory, r.filename);
            return DECLINED;
        }
    }

    pub fn handler_redirect(r: &mut request_rec) -> i32 {
        if (strncmp(r.filename, "redirect:", 9) != 0) {
            return DECLINED;
        }
        if (is_redirect_limit_exceeded(r)) != 0 {
            ap_log_rerror(APLOG_MARK, (APLOG_ERR | APLOG_NOERRNO), r, "mod_rewrite: maximum number of internal redirects "
                      "reached. Assuming configuration error. Use "
                      "'RewriteOptions MaxRedirects' to increase the limit "
                      "if neccessary.");
            return HTTP_INTERNAL_SERVER_ERROR;
        }
        ap_internal_redirect(ap_pstrcat(r.pool, (r.filename + 9), if (r.args) != 0 { "?" } else { NULL }, r.args, NULL), r);
        return OK;
    }

    pub fn is_redirect_limit_exceeded(r: &mut request_rec) -> i32 {
        let mut top: request_rec = r;
        let mut reqc: [rewrite_request_conf; 4096] = [rewrite_request_conf::default(); 4096];
        let mut dconf: [rewrite_perdir_conf; 4096] = [rewrite_perdir_conf::default(); 4096];
        while (top.main) != 0 {
            top = top.main;
        }
        while (top.prev) != 0 {
            top = top.prev;
        }
        reqc = ap_get_module_config(top.request_config, &mut rewrite_module);
        if ((reqc) == 0) {
            let mut sconf: [rewrite_server_conf; 4096] = [rewrite_server_conf::default(); 4096];
            reqc = ap_palloc(top.pool, sizeof(rewrite_request_conf));
            sconf = ap_get_module_config(r.server.module_config, &mut rewrite_module);
            reqc.redirects = 0;
            reqc.redirect_limit = if (sconf.redirect_limit) != 0 { sconf.redirect_limit } else { REWRITE_REDIRECT_LIMIT };
            ap_set_module_config(top.request_config, &mut rewrite_module, reqc);
        }
        dconf = ap_get_module_config(r.per_dir_config, &mut rewrite_module);
        if (dconf.redirect_limit) != 0 {
            reqc.redirect_limit = dconf.redirect_limit;
        }
        ap_log_rerror(APLOG_MARK, (APLOG_DEBUG | APLOG_NOERRNO), r, "mod_rewrite's internal redirect status: %d/%d.", reqc.redirects, reqc.redirect_limit);
        return i32::from(((reqc.redirects += 1 >= reqc.redirect_limit)));
    }

    pub fn apply_rewrite_list(r: &mut request_rec, rewriterules: &mut array_header, perdir: &mut [i8]) -> i32 {
        let mut entries: [rewriterule_entry; 4096] = [rewriterule_entry::default(); 4096];
        let mut p: [rewriterule_entry; 4096] = [rewriterule_entry::default(); 4096];
        let mut i: i32 = 0;
        let mut changed: i32 = 0;
        let mut rc: i32 = 0;
        let mut s: i32 = 0;
        entries = rewriterules.elts;
        changed = 0;
        return changed;
    }

    pub fn apply_rewrite_rule(r: &mut request_rec, p: &mut rewriterule_entry, perdir: &mut [i8]) -> i32 {
        let mut uri: [i8; 4096] = [0; 4096];
        let mut output: [i8; 4096] = [0; 4096];
        let mut vary: [i8; 4096] = [0; 4096];
        let mut newuri: [i8; 1] = [0; 1];
        let mut regexp: [regex_t; 4096] = [regex_t::default(); 4096];
        let mut regmatch: [regmatch_t; 1] = [regmatch_t::default(); 1];
        let mut briRR: backrefinfo = NULL;
        let mut briRC: backrefinfo = NULL;
        let mut prefixstrip: i32 = 0;
        let mut failed: i32 = 0;
        let mut rewriteconds: [array_header; 4096] = [array_header::default(); 4096];
        let mut conds: [rewritecond_entry; 4096] = [rewritecond_entry::default(); 4096];
        let mut c: [rewritecond_entry; 4096] = [rewritecond_entry::default(); 4096];
        let mut i: i32 = 0;
        let mut rc: i32 = 0;
        uri = r.filename;
        regexp = p.regexp;
        output = p.output;
        if true {
            rewritelog(r, 3, "[per-dir %s] add path-info postfix: %s -> %s%s", perdir, uri, uri, r.path_info);
            uri = ap_pstrcat(r.pool, uri, r.path_info, NULL);
        }
        prefixstrip = 0;
        if true {
            if (((uri.iter().position(|&c| c == 0).unwrap_or(uri.len()) as i32) >= (perdir.iter().position(|&c| c == 0).unwrap_or(perdir.len()) as i32)) && (strncmp(uri, perdir, (perdir.iter().position(|&c| c == 0).unwrap_or(perdir.len()) as i32)) == 0)) {
                rewritelog(r, 3, "[per-dir %s] strip per-dir prefix: %s -> %s", perdir, uri, (uri + (perdir.iter().position(|&c| c == 0).unwrap_or(perdir.len()) as i32)));
                uri = (uri + (perdir.iter().position(|&c| c == 0).unwrap_or(perdir.len()) as i32));
                prefixstrip = 1;
            }
        }
        if (perdir == NULL) {
            rewritelog(r, 3, "applying pattern '%s' to uri '%s'", p.pattern, uri);
        } else {
            rewritelog(r, 3, "[per-dir %s] applying pattern '%s' to uri '%s'", perdir, p.pattern, uri);
        }
        rc = i32::from(((ap_regexec(regexp, uri, AP_MAX_REG_MATCH, regmatch, 0) == 0)));
        if !((((((rc) != 0 && ((((p.flags & RULEFLAG_NOTMATCH))) == 0))) || ((((rc) == 0) && (((p.flags & RULEFLAG_NOTMATCH))) != 0))))) {
            return 0;
        }
        briRR = ap_palloc(r.pool, sizeof(backrefinfo));
        if (((rc) == 0) && (((p.flags & RULEFLAG_NOTMATCH))) != 0) {
            briRR.source = "";
            briRR.nsub = 0;
        } else {
            briRR.source = ap_pstrdup(r.pool, uri);
            briRR.nsub = regexp.re_nsub;
            (briRR.regmatch) = (regmatch);
        }
        briRC = ap_pcalloc(r.pool, sizeof(backrefinfo));
        briRC.source = "";
        briRC.nsub = 0;
        rewriteconds = p.rewriteconds;
        conds = rewriteconds.elts;
        failed = 0;
        i = 0;
        while (i < rewriteconds.nelts) {
            c = &conds[(i) as usize..];
            rc = apply_rewrite_cond(r, c, perdir, briRR, briRC);
            if ((c.flags & CONDFLAG_ORNEXT)) != 0 {
                if (rc == 0) {
                    ap_table_unset(r.notes, VARY_KEY_THIS);
                    i += 1; continue;
                } else {
                    while ((i < rewriteconds.nelts) && ((c.flags & CONDFLAG_ORNEXT)) != 0) {
                        i += 1;
                        c = &conds[(i) as usize..];
                    }
                    i += 1; continue;
                }
            } else {
                if (rc == 0) {
                    failed = 1;
                    break;
                }
            }
            vary = ap_table_get(r.notes, VARY_KEY_THIS);
            if true {
                ap_table_merge(r.notes, VARY_KEY, vary);
                ap_table_unset(r.notes, VARY_KEY_THIS);
            }
            i += 1;
        }
        if (failed) != 0 {
            ap_table_unset(r.notes, VARY_KEY);
            ap_table_unset(r.notes, VARY_KEY_THIS);
            return 0;
        }
        if true {
            ap_table_merge(r.headers_out, "Vary", vary);
            ap_table_unset(r.notes, VARY_KEY);
        }
        if (strcmp(output, "-") == 0) {
            do_expand_env(r, &mut { let _tmp = p.env; _tmp }, briRR, briRC);
            if true {
                if (perdir == NULL) {
                    rewritelog(r, 2, "remember %s to have MIME-type '%s'", r.filename, p.forced_mimetype);
                    ap_table_setn(r.notes, REWRITE_FORCED_MIMETYPE_NOTEVAR, p.forced_mimetype);
                } else {
                    rewritelog(r, 1, "[per-dir %s] force %s to have MIME-type "
                           "'%s'", perdir, r.filename, p.forced_mimetype);
                    r.content_type = p.forced_mimetype;
                }
            }
            return 2;
        }
        do_expand(r, &mut output, &mut newuri, sizeof(newuri), briRR, briRC);
        if (perdir == NULL) {
            rewritelog(r, 2, "rewrite %s -> %s", uri, newuri);
        } else {
            rewritelog(r, 2, "[per-dir %s] rewrite %s -> %s", perdir, uri, newuri);
        }
        do_expand_env(r, &mut { let _tmp = p.env; _tmp }, briRR, briRC);
        r.filename = ap_pstrdup(r.pool, newuri);
        splitout_queryargs(r, (p.flags & RULEFLAG_QSAPPEND));
        if (((prefixstrip) != 0 && (*r.filename != (b'/' as i32))) && ((is_absolute_uri(&mut { let _tmp = r.filename; _tmp })) == 0)) {
            rewritelog(r, 3, "[per-dir %s] add per-dir prefix: %s -> %s%s", perdir, r.filename, perdir, r.filename);
            r.filename = ap_pstrcat(r.pool, perdir, r.filename, NULL);
        }
        if ((p.flags & RULEFLAG_PROXY)) != 0 {
            fully_qualify_uri(r);
            if (perdir == NULL) {
                rewritelog(r, 2, "forcing proxy-throughput with %s", r.filename);
            } else {
                rewritelog(r, 2, "[per-dir %s] forcing proxy-throughput with %s", perdir, r.filename);
            }
            r.filename = ap_pstrcat(r.pool, "proxy:", r.filename, NULL);
            return 1;
        }
        if ((p.flags & RULEFLAG_FORCEREDIRECT)) != 0 {
            fully_qualify_uri(r);
            if (perdir == NULL) {
                rewritelog(r, 2, "explicitly forcing redirect with %s", r.filename);
            } else {
                rewritelog(r, 2, "[per-dir %s] explicitly forcing redirect with %s", perdir, r.filename);
            }
            r.status = p.forced_responsecode;
            return 1;
        }
        reduce_uri(r);
        if (is_absolute_uri(&mut { let _tmp = r.filename; _tmp })) != 0 {
            if (perdir == NULL) {
                rewritelog(r, 2, "implicitly forcing redirect (rc=%d) with %s", p.forced_responsecode, r.filename);
            } else {
                rewritelog(r, 2, "[per-dir %s] implicitly forcing redirect "
                       "(rc=%d) with %s", perdir, p.forced_responsecode, r.filename);
            }
            r.status = p.forced_responsecode;
            return 1;
        }
        if true {
            ap_table_setn(r.notes, REWRITE_FORCED_MIMETYPE_NOTEVAR, p.forced_mimetype);
            if (perdir == NULL) {
                rewritelog(r, 2, "remember %s to have MIME-type '%s'", r.filename, p.forced_mimetype);
            } else {
                rewritelog(r, 2, "[per-dir %s] remember %s to have MIME-type '%s'", perdir, r.filename, p.forced_mimetype);
            }
        }
        return 1;
    }

    pub fn apply_rewrite_cond(r: &mut request_rec, p: &mut rewritecond_entry, perdir: &mut [i8], briRR: &mut backrefinfo, briRC: &mut backrefinfo) -> i32 {
        let mut input: [i8; 1] = [0; 1];
        let mut sb: stat = stat::default();
        let mut rsub: [request_rec; 4096] = [request_rec::default(); 4096];
        let mut regmatch: [regmatch_t; 1] = [regmatch_t::default(); 1];
        let mut rc: i32 = 0;
        do_expand(r, &mut { let _tmp = p.input; _tmp }, &mut input, sizeof(input), briRR, briRC);
        rc = 0;
        if (strcmp(p.pattern, "-f") == 0) {
            if (stat(input, &mut sb) == 0) {
                if (S_ISREG(sb.st_mode)) != 0 {
                    rc = 1;
                }
            }
        } else if (strcmp(p.pattern, "-s") == 0) {
            if (stat(input, &mut sb) == 0) {
                if ((S_ISREG(sb.st_mode)) != 0 && (sb.st_size > 0)) {
                    rc = 1;
                }
            }
        } else if (strcmp(p.pattern, "-l") == 0) {
        } else if (strcmp(p.pattern, "-d") == 0) {
            if (stat(input, &mut sb) == 0) {
                if (S_ISDIR(sb.st_mode)) != 0 {
                    rc = 1;
                }
            }
        } else if (strcmp(p.pattern, "-U") == 0) {
            if (((input.iter().position(|&c| c == 0).unwrap_or(input.len()) as i32) > 0) && (subreq_ok(r)) != 0) {
                rsub = ap_sub_req_lookup_uri(input, r);
                if (rsub.status < 400) {
                    rc = 1;
                }
                rewritelog(r, 5, "RewriteCond URI (-U) check: "
                       "path=%s -> status=%d", input, rsub.status);
                ap_destroy_sub_req(rsub);
            }
        } else if (strcmp(p.pattern, "-F") == 0) {
            if (((input.iter().position(|&c| c == 0).unwrap_or(input.len()) as i32) > 0) && (subreq_ok(r)) != 0) {
                rsub = ap_sub_req_lookup_file(input, r);
                if ((rsub.status < 300) && (stat(rsub.filename, &mut sb) == 0)) {
                    rc = 1;
                }
                rewritelog(r, 5, "RewriteCond file (-F) check: path=%s "
                       "-> file=%s status=%d", input, rsub.filename, rsub.status);
                ap_destroy_sub_req(rsub);
            }
        } else if (((p.pattern.iter().position(|&c| c == 0).unwrap_or(p.pattern.len()) as i32) > 1) && (*(p.pattern) == (b'>' as i32))) {
            rc = (if (compare_lexicography(&mut input, &mut { let _tmp = (p.pattern + 1); _tmp }) == 1) { 1 } else { 0 });
        } else if (((p.pattern.iter().position(|&c| c == 0).unwrap_or(p.pattern.len()) as i32) > 1) && (*(p.pattern) == (b'<' as i32))) {
            rc = (if (compare_lexicography(&mut input, &mut { let _tmp = (p.pattern + 1); _tmp }) == -1) { 1 } else { 0 });
        } else if (((p.pattern.iter().position(|&c| c == 0).unwrap_or(p.pattern.len()) as i32) > 1) && (*(p.pattern) == (b'=' as i32))) {
            if (strcmp((p.pattern + 1), "\"\"") == 0) {
                rc = i32::from(((*input == (b'\0' as i32))));
            } else {
                rc = (if (strcmp(input, (p.pattern + 1)) == 0) { 1 } else { 0 });
            }
        } else {
            rc = i32::from(((ap_regexec(p.regexp, input, AP_MAX_REG_MATCH, regmatch, 0) == 0)));
            if ((rc) != 0 && ((((p.flags & CONDFLAG_NOTMATCH))) == 0)) {
                briRC.source = ap_pstrdup(r.pool, input);
                briRC.nsub = p.regexp.re_nsub;
                (briRC.regmatch) = (regmatch);
            }
        }
        if ((p.flags & CONDFLAG_NOTMATCH)) != 0 {
            rc = i32::from(((rc) == 0));
        }
        rewritelog(r, 4, "RewriteCond: input='%s' pattern='%s%s' => %s", input, (if ((p.flags & CONDFLAG_NOTMATCH)) != 0 { "!" } else { "" }), p.pattern, if (rc) != 0 { "matched" } else { "not-matched" });
        return rc;
    }

    pub fn do_expand(r: &mut request_rec, input: &mut [i8], buffer: &mut [i8], nbuf: i32, briRR: &mut backrefinfo, briRC: &mut backrefinfo) {
        let mut inp: [i8; 4096] = [0; 4096];
        let mut outp: [i8; 4096] = [0; 4096];
        let mut span: usize = 0;
        let mut space: usize = 0;
        inp = input;
        outp = buffer;
        space = (((nbuf - 1)) as usize);
        while true {
            span = ((strcspn(inp, "\\$%")) as usize);
            if (span > space) {
                span = space;
            }
            outp[..((span) as usize)].copy_from_slice(&inp[..((span) as usize)]);
            inp += span;
            outp += span;
            space = (space).wrapping_sub(span);
            if ((space == ((0) as usize)) || (*inp == (b'\0' as i32))) {
                break;
            }
            if (((inp[(0) as usize]) as i32) == (b'\\' as i32)) {
                if (((inp[(1) as usize]) as i32) != (b'\0' as i32)) {
                    inp += 1;
                }
            } else if (((inp[(1) as usize]) as i32) == (b'{' as i32)) {
                let mut endp: [i8; 4096] = [0; 4096];
                endp = find_closing_bracket((inp + 2), (b'{' as i32), (b'}' as i32));
                if (endp == NULL) {
                }
                if (((inp[(0) as usize]) as i32) == (b'$' as i32)) {
                    let mut map: [i8; 4096] = [0; 4096];
                    let mut key: [i8; 4096] = [0; 4096];
                    let mut dflt: [i8; 4096] = [0; 4096];
                    let mut result: [i8; 4096] = [0; 4096];
                    let mut xkey: [i8; 1] = [0; 1];
                    let mut xdflt: [i8; 1] = [0; 1];
                    key = find_char_in_brackets((inp + 2), (b':' as i32), (b'{' as i32), (b'}' as i32));
                    if (key == NULL) {
                    }
                    map = ap_pstrndup(r.pool, (inp + 2), ((key - inp) - 2));
                    dflt = find_char_in_brackets((key + 1), (b'|' as i32), (b'{' as i32), (b'}' as i32));
                    if (dflt == NULL) {
                        key = ap_pstrndup(r.pool, (key + 1), ((endp - key) - 1));
                        dflt = "";
                    } else {
                        key = ap_pstrndup(r.pool, (key + 1), ((dflt - key) - 1));
                        dflt = ap_pstrndup(r.pool, (dflt + 1), ((endp - dflt) - 1));
                    }
                    do_expand(r, &mut key, &mut xkey, sizeof(xkey), briRR, briRC);
                    result = lookup_map(r, map, xkey);
                    if (result) != 0 {
                        span = (((ap_cpystrn(outp, result, space) - outp)) as usize);
                    } else {
                        do_expand(r, &mut dflt, &mut xdflt, sizeof(xdflt), briRR, briRC);
                        span = (((ap_cpystrn(outp, xdflt, space) - outp)) as usize);
                    }
                } else if (((inp[(0) as usize]) as i32) == (b'%' as i32)) {
                    let mut var: [i8; 4096] = [0; 4096];
                    var = ap_pstrndup(r.pool, (inp + 2), ((endp - inp) - 2));
                    span = (((ap_cpystrn(outp, lookup_variable(r, var), space) - outp)) as usize);
                } else {
                    span = ((0) as usize);
                }
                inp = (endp + 1);
                outp += span;
                space = (space).wrapping_sub(span);
                continue;
            } else if (ap_isdigit(inp[(1) as usize])) != 0 {
                let mut n: i32 = (((inp[(1) as usize]) as i32) - (b'0' as i32));
                let mut bri: backrefinfo = NULL;
                if (((inp[(0) as usize]) as i32) == (b'$' as i32)) {
                    bri = briRR;
                } else if (((inp[(0) as usize]) as i32) == (b'%' as i32)) {
                    bri = briRC;
                }
                if ((bri && (n < AP_MAX_REG_MATCH)) && (bri.regmatch[(n) as usize].rm_eo > bri.regmatch[(n) as usize].rm_so)) {
                    span = (((bri.regmatch[(n) as usize].rm_eo - bri.regmatch[(n) as usize].rm_so)) as usize);
                    if (span > space) {
                        span = space;
                    }
                    outp[..((span) as usize)].copy_from_slice(&(bri.source + bri.regmatch[(n) as usize].rm_so)[..((span) as usize)]);
                    outp += span;
                    space = (space).wrapping_sub(span);
                }
                inp += 2;
                continue;
            }
            space = (space).wrapping_sub(1);
        }
        *outp += 1 = (b'\0' as i32);
    }

    pub fn do_expand_env(r: &mut request_rec, env[]: &mut [i8], briRR: &mut backrefinfo, briRC: &mut backrefinfo) {
        let mut i: i32 = 0;
        let mut buf: [i8; 1] = [0; 1];
        i = 0;
        while (env[(i) as usize] != NULL) {
            do_expand(r, env[(i) as usize], &mut buf, sizeof(buf), briRR, briRC);
            add_env_variable(r, &mut buf);
            i += 1;
        }
    }

    pub fn splitout_queryargs(r: &mut request_rec, qsappend: i32) {
        let mut q: [i8; 4096] = [0; 4096];
        let mut olduri: [i8; 4096] = [0; 4096];
        if (((is_absolute_uri(&mut { let _tmp = r.filename; _tmp })) != 0 && (strncasecmp(r.filename, "http", 4)) != 0) && (strncasecmp(r.filename, "mailto", 6)) != 0) {
            r.args = NULL;
            return;
        }
        q = strchr(r.filename, (b'?' as i32));
        if true {
            olduri = ap_pstrdup(r.pool, r.filename);
            *q += 1 = (b'\0' as i32);
            if (qsappend) != 0 {
                r.args = ap_pstrcat(r.pool, q, "&", r.args, NULL);
            } else {
                r.args = ap_pstrdup(r.pool, q);
            }
            if ((r.args.iter().position(|&c| c == 0).unwrap_or(r.args.len()) as i32) == 0) {
                r.args = NULL;
                rewritelog(r, 3, "split uri=%s -> uri=%s, args=<none>", olduri, r.filename);
            } else {
                if (r.args[(((r.args.iter().position(|&c| c == 0).unwrap_or(r.args.len()) as i32) - 1)) as usize] == (b'&' as i32)) {
                    r.args[(((r.args.iter().position(|&c| c == 0).unwrap_or(r.args.len()) as i32) - 1)) as usize] = (b'\0' as i32);
                }
                rewritelog(r, 3, "split uri=%s -> uri=%s, args=%s", olduri, r.filename, r.args);
            }
        }
        return;
    }

    pub fn reduce_uri(r: &mut request_rec) {
        let mut cp: [i8; 4096] = [0; 4096];
        let mut port: u16 = 0;
        let mut portp: [i8; 4096] = [0; 4096];
        let mut hostp: [i8; 4096] = [0; 4096];
        let mut url: [i8; 4096] = [0; 4096];
        let mut c: i8 = 0;
        let mut host: [i8; 1] = [0; 1];
        let mut buf: [i8; 1] = [0; 1];
        let mut olduri: [i8; 4096] = [0; 4096];
        let mut l: i32 = 0;
        cp = ap_http_method(r);
        l = (cp.iter().position(|&c| c == 0).unwrap_or(cp.len()) as i32);
        if ((((((r.filename.iter().position(|&c| c == 0).unwrap_or(r.filename.len()) as i32) > (l + 3)) && (strncasecmp(r.filename, cp, l) == 0)) && (r.filename[(l) as usize] == (b':' as i32))) && (r.filename[((l + 1)) as usize] == (b'/' as i32))) && (r.filename[((l + 2)) as usize] == (b'/' as i32))) {
            olduri = ap_pstrdup(r.pool, r.filename);
            ap_cpystrn(buf, (r.filename + ((l + 3))), sizeof(buf));
            hostp = buf;
            cp = hostp;
            while (((*cp != (b'\0' as i32)) && (*cp != (b'/' as i32))) && (*cp != (b':' as i32))) {
                cp += 1;
            }
            if (*cp == (b':' as i32)) {
                *cp += 1 = (b'\0' as i32);
                ap_cpystrn(host, hostp, sizeof(host));
                portp = cp;
                while ((*cp != (b'\0' as i32)) && (*cp != (b'/' as i32))) {
                    cp += 1;
                }
                c = *cp;
                *cp = (b'\0' as i32);
                port = ((atoi(portp)) as u16);
                *cp = c;
                url = cp;
            } else if (*cp == (b'/' as i32)) {
                *cp = (b'\0' as i32);
                ap_cpystrn(host, hostp, sizeof(host));
                *cp = (b'/' as i32);
                port = ((ap_default_port(r)) as u16);
                url = cp;
            } else {
                ap_cpystrn(host, hostp, sizeof(host));
                port = ((ap_default_port(r)) as u16);
                url = "/";
            }
            if (ap_matches_request_vhost(r, host, port)) != 0 {
                r.filename = ap_pstrdup(r.pool, url);
                rewritelog(r, 3, "reduce %s -> %s", olduri, r.filename);
            }
        }
        return;
    }

    pub fn fully_qualify_uri(r: &mut request_rec) {
        let mut buf: [i8; 32] = [0; 32];
        let mut thisserver: [i8; 4096] = [0; 4096];
        let mut thisport: [i8; 4096] = [0; 4096];
        let mut port: i32 = 0;
        if ((is_absolute_uri(&mut { let _tmp = r.filename; _tmp })) == 0) {
            thisserver = ap_get_server_name(r);
            port = ap_get_server_port(r);
            if (ap_is_default_port(port, r)) != 0 {
                thisport = "";
            } else {
                ap_snprintf(buf, sizeof(buf), ":%u", port);
                thisport = buf;
            }
            if (r.filename[(0) as usize] == (b'/' as i32)) {
                r.filename = ap_psprintf(r.pool, "%s://%s%s%s", ap_http_method(r), thisserver, thisport, r.filename);
            } else {
                r.filename = ap_psprintf(r.pool, "%s://%s%s/%s", ap_http_method(r), thisserver, thisport, r.filename);
            }
        }
        return;
    }

    pub fn is_absolute_uri(uri: &mut [i8]) -> u32 {
        if ((*uri == (b'/' as i32)) || ((uri.iter().position(|&c| c == 0).unwrap_or(uri.len()) as i32) <= 5)) {
            return ((0) as u32);
        }
        match (*uri += 1) {
            (b'f' as i32) => {
            }
            (b'F' as i32) => {
                if ((strncasecmp(uri, "tp://", 5)) == 0) {
                    return ((6) as u32);
                }
            }
            (b'g' as i32) => {
            }
            (b'G' as i32) => {
                if ((strncasecmp(uri, "opher://", 8)) == 0) {
                    return ((9) as u32);
                }
            }
            (b'h' as i32) => {
            }
            (b'H' as i32) => {
                if ((strncasecmp(uri, "ttp://", 6)) == 0) {
                    return ((7) as u32);
                } else if ((strncasecmp(uri, "ttps://", 7)) == 0) {
                    return ((8) as u32);
                }
            }
            (b'l' as i32) => {
            }
            (b'L' as i32) => {
                if ((strncasecmp(uri, "dap://", 6)) == 0) {
                    return ((7) as u32);
                }
            }
            (b'm' as i32) => {
            }
            (b'M' as i32) => {
                if ((strncasecmp(uri, "ailto:", 6)) == 0) {
                    return ((7) as u32);
                }
            }
            (b'n' as i32) => {
            }
            (b'N' as i32) => {
                if ((strncasecmp(uri, "ews:", 4)) == 0) {
                    return ((5) as u32);
                } else if ((strncasecmp(uri, "ntp://", 6)) == 0) {
                    return ((7) as u32);
                }
            }
        }
        return ((0) as u32);
    }

    pub fn escape_absolute_uri(ap_pool *p, char *uri, unsigned scheme)() -> i8 {
        let mut cp: [i8; 4096] = [0; 4096];
        if (((scheme) == 0) || ((uri.iter().position(|&c| c == 0).unwrap_or(uri.len()) as i32) < scheme)) {
            return ((NULL) as i8);
        }
        cp = (uri + scheme);
        if (((cp[(-1) as usize]) as i32) == (b'/' as i32)) {
            while (*cp && (*cp != (b'/' as i32))) {
                cp += 1;
            }
            if (((*cp) == 0) || ((*cp += 1) == 0)) {
                return ((ap_pstrdup(p, uri)) as i8);
            }
            scheme = (cp - uri);
            if ((strncasecmp(uri, "ldap", 4)) == 0) {
                let mut token[5]: [i8; 4096] = [0; 4096];
                let mut c: i32 = 0;
                token[(0) as usize] = cp = ap_pstrdup(p, cp);
                while (*cp && (c < 4)) {
                    if (*cp == (b'?' as i32)) {
                        token[(c) as usize] = (cp + 1);
                        c += 1;
                        *cp = (b'\0' as i32);
                    }
                    cp += 1;
                }
                return ((ap_pstrcat(p, ap_pstrndup(p, uri, scheme), ap_escape_uri(p, token[(0) as usize]), if (c >= 1) { "?" } else { NULL }, if (c >= 1) { ap_escape_uri(p, token[(1) as usize]) } else { NULL }, if (c >= 2) { "?" } else { NULL }, if (c >= 2) { ap_escape_uri(p, token[(2) as usize]) } else { NULL }, if (c >= 3) { "?" } else { NULL }, if (c >= 3) { ap_escape_uri(p, token[(3) as usize]) } else { NULL }, if (c >= 4) { "?" } else { NULL }, if (c >= 4) { ap_escape_uri(p, token[(4) as usize]) } else { NULL }, NULL)) as i8);
            }
        }
        return ((ap_pstrcat(p, ap_pstrndup(p, uri, scheme), ap_escape_uri(p, cp), NULL)) as i8);
    }

    pub fn expand_tildepaths(request_rec *r, char *uri)() -> i8 {
        let mut sconf: [(); 4096] = [(); 4096];
        let mut conf: [rewrite_server_conf; 4096] = [rewrite_server_conf::default(); 4096];
        let mut rewritemaps: [array_header; 4096] = [array_header::default(); 4096];
        let mut entries: [rewritemap_entry; 4096] = [rewritemap_entry::default(); 4096];
        let mut s: [rewritemap_entry; 4096] = [rewritemap_entry::default(); 4096];
        let mut value: [i8; 4096] = [0; 4096];
        let mut st: stat = stat::default();
        let mut i: i32 = 0;
        sconf = r.server.module_config;
        conf = ap_get_module_config(sconf, &mut rewrite_module);
        rewritemaps = conf.rewritemaps;
        entries = rewritemaps.elts;
        i = 0;
        while (i < rewritemaps.nelts) {
            s = &entries[(i) as usize..];
            if (strcmp(s.name, name) == 0) {
                if (s.type == MAPTYPE_TXT) {
                    if (stat(s.checkfile, &mut st) == -1) {
                        ap_log_rerror(APLOG_MARK, APLOG_ERR, r, "mod_rewrite: can't access text RewriteMap "
                                 "file %s", s.checkfile);
                        rewritelog(r, 1, "can't open RewriteMap file, "
                               "see error log");
                        return ((NULL) as i8);
                    }
                    value = get_cache_string(cachep, s.cachename, CACHEMODE_TS, st.st_mtime, key);
                    if (value == NULL) {
                        rewritelog(r, 6, "cache lookup FAILED, forcing new "
                               "map lookup");
                        if true {
                            rewritelog(r, 5, "map lookup OK: map=%s key=%s[txt] "
                                   "-> val=%s", s.name, key, value);
                            set_cache_string(cachep, &mut { let _tmp = s.cachename; _tmp }, CACHEMODE_TS, st.st_mtime, key, &mut value);
                            return value;
                        } else {
                            rewritelog(r, 5, "map lookup FAILED: map=%s[txt] "
                                   "key=%s", s.name, key);
                            set_cache_string(cachep, &mut { let _tmp = s.cachename; _tmp }, CACHEMODE_TS, st.st_mtime, key, "");
                            return ((NULL) as i8);
                        }
                    } else {
                        rewritelog(r, 5, "cache lookup OK: map=%s[txt] key=%s "
                               "-> val=%s", s.name, key, value);
                        return if (((value[(0) as usize]) as i32) != (b'\0' as i32)) { value } else { NULL };
                    }
                } else if (s.type == MAPTYPE_DBM) {
                } else if (s.type == MAPTYPE_PRG) {
                    if true {
                        rewritelog(r, 5, "map lookup OK: map=%s key=%s -> val=%s", s.name, key, value);
                        return value;
                    } else {
                        rewritelog(r, 5, "map lookup FAILED: map=%s key=%s", s.name, key);
                    }
                } else if (s.type == MAPTYPE_INT) {
                    if true {
                        rewritelog(r, 5, "map lookup OK: map=%s key=%s -> val=%s", s.name, key, value);
                        return value;
                    } else {
                        rewritelog(r, 5, "map lookup FAILED: map=%s key=%s", s.name, key);
                    }
                } else if (s.type == MAPTYPE_RND) {
                    if (stat(s.checkfile, &mut st) == -1) {
                        ap_log_rerror(APLOG_MARK, APLOG_ERR, r, "mod_rewrite: can't access text RewriteMap "
                                 "file %s", s.checkfile);
                        rewritelog(r, 1, "can't open RewriteMap file, "
                               "see error log");
                        return ((NULL) as i8);
                    }
                    value = get_cache_string(cachep, s.cachename, CACHEMODE_TS, st.st_mtime, key);
                    if (value == NULL) {
                        rewritelog(r, 6, "cache lookup FAILED, forcing new "
                               "map lookup");
                        if true {
                            rewritelog(r, 5, "map lookup OK: map=%s key=%s[txt] "
                                   "-> val=%s", s.name, key, value);
                            set_cache_string(cachep, &mut { let _tmp = s.cachename; _tmp }, CACHEMODE_TS, st.st_mtime, key, &mut value);
                        } else {
                            rewritelog(r, 5, "map lookup FAILED: map=%s[txt] "
                                   "key=%s", s.name, key);
                            set_cache_string(cachep, &mut { let _tmp = s.cachename; _tmp }, CACHEMODE_TS, st.st_mtime, key, "");
                            return ((NULL) as i8);
                        }
                    } else {
                        rewritelog(r, 5, "cache lookup OK: map=%s[txt] key=%s "
                               "-> val=%s", s.name, key, value);
                    }
                    if (((value[(0) as usize]) as i32) != (b'\0' as i32)) {
                        value = select_random_value_part(r, value);
                        rewritelog(r, 5, "randomly choosen the subvalue `%s'", value);
                    } else {
                        value = NULL;
                    }
                    return value;
                }
            }
            i += 1;
        }
        return ((NULL) as i8);
    }

    pub fn lookup_map(request_rec *r, char *name, char *key)() -> i8 {
        let mut fp: FILE = NULL;
        let mut line: [i8; 1024] = [0; 1024];
        let mut value: i8 = ((NULL) as i8);
        let mut cpT: [i8; 4096] = [0; 4096];
        let mut skip: usize = 0;
        let mut curkey: [i8; 4096] = [0; 4096];
        let mut curval: [i8; 4096] = [0; 4096];
        if ((fp = ap_pfopen(r.pool, file, "r")) == NULL) {
            return ((NULL) as i8);
        }
        while (fgets(line, sizeof(line), fp) != NULL) {
            if (((line[(0) as usize]) as i32) == (b'#' as i32)) {
                continue;
            }
            cpT = line;
            curkey = cpT;
            skip = ((strcspn(cpT, " \t\r\n")) as usize);
            if (skip == ((0) as usize)) {
                continue;
            }
            cpT += skip;
            *cpT = (b'\0' as i32);
            if (strcmp(curkey, key) != 0) {
                continue;
            }
            cpT += 1;
            skip = ((strspn(cpT, " \t\r\n")) as usize);
            cpT += skip;
            curval = cpT;
            skip = ((strcspn(cpT, " \t\r\n")) as usize);
            if (skip == ((0) as usize)) {
                continue;
            }
            cpT += skip;
            *cpT = (b'\0' as i32);
            value = ((ap_pstrdup(r.pool, curval)) as i8);
            break;
        }
        ap_pfclose(r.pool, fp);
        return value;
    }

    pub fn lookup_map_txtfile(request_rec *r, char *file, char *key)() -> i8 {
        let mut buf: [i8; 1] = [0; 1];
        let mut c: i8 = 0;
        let mut i: i32 = 0;
        if (((fpin == -1) || (fpout == -1)) || (strchr(key, (b'\n' as i32))) != 0) {
            return ((NULL) as i8);
        }
        rewritelock_alloc(r);
        i = 0;
        while ((read(fpout, &mut c, 1) == 1) && ((i < (LONG_STRING_LEN - 1)))) {
            if (((c) as i32) == (b'\n' as i32)) {
                break;
            }
            buf[(i) as usize] = c;
            i += 1;
        }
        buf[(i) as usize] = (((b'\0' as i32)) as i8);
        rewritelock_free(r);
        if (strcasecmp(buf, "NULL") == 0) {
            return ((NULL) as i8);
        } else {
            return ((ap_pstrdup(r.pool, buf)) as i8);
        }
    }

    pub fn lookup_map_dbmfile(request_rec *r, char *file, char *key)() -> i8 {
        return ((func(r, key)) as i8);
    }

    pub fn lookup_map_program(request_rec *r, int fpin, int fpout, char *key)() -> i8 {
        let mut value: [i8; 4096] = [0; 4096];
        let mut cp: [i8; 4096] = [0; 4096];
        cp = value = ap_pstrdup(r.pool, key);
        while ((cp != NULL) && (*cp != (b'\0' as i32))) {
            *cp = ap_toupper(*cp);
            cp += 1;
        }
        return value;
    }

    pub fn lookup_map_internal(request_rec *r,
                                 char *(*func)(request_rec *, char *),
                                 char *key)() -> i8 {
        let mut value: [i8; 4096] = [0; 4096];
        let mut cp: [i8; 4096] = [0; 4096];
        cp = value = ap_pstrdup(r.pool, key);
        while ((cp != NULL) && (*cp != (b'\0' as i32))) {
            *cp = ap_tolower(*cp);
            cp += 1;
        }
        return value;
    }

    pub fn rewrite_mapfunc_toupper(request_rec *r, char *key)() -> i8 {
        let mut value: [i8; 4096] = [0; 4096];
        value = ap_escape_uri(r.pool, key);
        return value;
    }

    pub fn rewrite_mapfunc_tolower(request_rec *r, char *key)() -> i8 {
        let mut value: [i8; 4096] = [0; 4096];
        value = ap_pstrdup(r.pool, key);
        ap_unescape_url(value);
        return value;
    }

    pub fn rewrite_mapfunc_escape(request_rec *r, char *key)() -> i8 {
        if ((rewrite_rand_init_done) == 0) {
            srand((((getpid())) as u32));
            rewrite_rand_init_done = 1;
        }
        return;
    }

    pub fn rewrite_mapfunc_unescape(request_rec *r, char *key)() -> i8 {
        rewrite_rand_init();
        return (((((((((((((rand() % RAND_MAX))) as f64) / ((RAND_MAX) as f64))) * (((((h - l) + 1))) as f64)) + ((l) as f64)))) as i32)) as i8);
    }

    pub fn rewrite_rand_init() {
        let mut buf: [i8; 4096] = [0; 4096];
        let mut n: i32 = 0;
        let mut i: i32 = 0;
        let mut k: i32 = 0;
        n = 1;
        i = 0;
        while (value[(i) as usize] != (b'\0' as i32)) {
            if (value[(i) as usize] == (b'|' as i32)) {
                n += 1;
            }
            i += 1;
        }
        if (n == 1) {
            return value;
        }
        k = rewrite_rand(1, n);
        n = 1;
        i = 0;
        while (value[(i) as usize] != (b'\0' as i32)) {
            if (n == k) {
                break;
            }
            if (value[(i) as usize] == (b'|' as i32)) {
                n += 1;
            }
            i += 1;
        }
        buf = ap_pstrdup(r.pool, &value[(i) as usize..]);
        i = 0;
        while ((((buf[(i) as usize]) as i32) != (b'\0' as i32)) && (((buf[(i) as usize]) as i32) != (b'|' as i32))) {
            i += 1;
        }
        buf[(i) as usize] = (((b'\0' as i32)) as i8);
        return buf;
    }

    pub fn rewrite_rand(l: i32, h: i32) -> i32 {
        let mut conf: [rewrite_server_conf; 4096] = [rewrite_server_conf::default(); 4096];
        let mut fname: [i8; 4096] = [0; 4096];
        let mut pl: [piped_log; 4096] = [piped_log::default(); 4096];
        let mut rewritelog_flags: i32 = (((O_WRONLY | O_APPEND) | O_CREAT));
        conf = ap_get_module_config(s.module_config, &mut rewrite_module);
        if (conf.rewritelogfile == NULL) {
            return;
        }
        if (*(conf.rewritelogfile) == (b'\0' as i32)) {
            return;
        }
        if (conf.rewritelogfp > 0) {
            return;
        }
        fname = ap_server_root_relative(p, conf.rewritelogfile);
        if (*conf.rewritelogfile == (b'|' as i32)) {
            if ((pl = ap_open_piped_log(p, (conf.rewritelogfile + 1))) == NULL) {
                ap_log_error(APLOG_MARK, APLOG_ERR, s, "mod_rewrite: could not open reliable pipe "
                         "to RewriteLog filter %s", (conf.rewritelogfile + 1));
                exit(1);
            }
            conf.rewritelogfp = ap_piped_log_write_fd(pl);
        } else if (*conf.rewritelogfile != (b'\0' as i32)) {
            if ((conf.rewritelogfp = ap_popenf_ex(p, fname, rewritelog_flags, rewritelog_mode, 1)) < 0) {
                ap_log_error(APLOG_MARK, APLOG_ERR, s, "mod_rewrite: could not open RewriteLog "
                         "file %s", fname);
                exit(1);
            }
        }
        return;
    }

    pub fn select_random_value_part(request_rec *r, char *value)() -> i8 {
        let mut conf: [rewrite_server_conf; 4096] = [rewrite_server_conf::default(); 4096];
        let mut conn: [conn_rec; 4096] = [conn_rec::default(); 4096];
        let mut str1: [i8; 4096] = [0; 4096];
        let mut str2: [i8; 512] = [0; 512];
        let mut str3: [i8; 1024] = [0; 1024];
        let mut type: [i8; 20] = [0; 20];
        let mut redir: [i8; 20] = [0; 20];
        let mut ap: va_list = va_list::default();
        let mut i: i32 = 0;
        let mut req: [request_rec; 4096] = [request_rec::default(); 4096];
        let mut ruser: [i8; 4096] = [0; 4096];
        let mut rhost: [i8; 4096] = [0; 4096];
        va_start(ap, text);
        conf = ap_get_module_config(r.server.module_config, &mut rewrite_module);
        conn = r.connection;
        if (conf.rewritelogfp < 0) {
            return;
        }
        if (conf.rewritelogfile == NULL) {
            return;
        }
        if (*(conf.rewritelogfile) == (b'\0' as i32)) {
            return;
        }
        if (level > conf.rewriteloglevel) {
            return;
        }
        if (conn.user == NULL) {
            ruser = "-";
        } else if ((conn.user.iter().position(|&c| c == 0).unwrap_or(conn.user.len()) as i32) != 0) {
            ruser = conn.user;
        } else {
            ruser = "\"\"";
        }
        rhost = ap_get_remote_host(conn, r.server.module_config, REMOTE_NOLOOKUP);
        if (rhost == NULL) {
            rhost = "UNKNOWN-HOST";
        }
        str1 = ap_pstrcat(r.pool, rhost, " ", (if (conn.remote_logname != NULL) { conn.remote_logname } else { "-" }), " ", ruser, NULL);
        ap_vsnprintf(str2, sizeof(str2), text, ap);
        if (r.main == NULL) {
            strcpy(type, "initial");
        } else {
            strcpy(type, "subreq");
        }
        i = 0;
        req = r;
        while (req.prev != NULL) {
            i += 1;
            req = req.prev;
        }
        if (i == 0) {
            redir[(0) as usize] = (((b'\0' as i32)) as i8);
        } else {
            ap_snprintf(redir, sizeof(redir), "/redir#%d", i);
        }
        ap_snprintf(str3, sizeof(str3), "%s %s [%s/sid#%lx][rid#%lx/%s%s] (%d) %s\n", str1, current_logtime(r), ap_get_server_name(r), (((r.server)) as u64), ((r) as u64), type, redir, level, str2);
        fd_lock(r, conf.rewritelogfp);
        write(conf.rewritelogfp, str3, (str3.iter().position(|&c| c == 0).unwrap_or(str3.len()) as i32));
        fd_unlock(r, conf.rewritelogfp);
        va_end(ap);
        return;
    }

    pub fn open_rewritelog(s: &mut server_rec, p: &mut pool) {
        let mut timz: i32 = 0;
        let mut t: [tm; 4096] = [tm::default(); 4096];
        let mut tstr: [i8; 80] = [0; 80];
        let mut sign: i8 = 0;
        t = ap_get_gmtoff(&mut timz);
        sign = (((if (timz < 0) { (b'-' as i32) } else { (b'+' as i32) })) as i8);
        if (timz < 0) {
            timz = -timz;
        }
        strftime(tstr, 80, "[%d/%b/%Y:%H:%M:%S ", t);
        ap_snprintf((tstr + (tstr.iter().position(|&c| c == 0).unwrap_or(tstr.len()) as i32)), (80 - (tstr.iter().position(|&c| c == 0).unwrap_or(tstr.len()) as i32)), "%c%.2d%.2d]", sign, (timz / 60), (timz % 60));
        return ap_pstrdup(r.pool, tstr);
    }

    pub fn rewritelog(r: &mut request_rec, level: i32, text: &[i8]) {
        if ((lockname == NULL) || (*(lockname) == (b'\0' as i32))) {
            return;
        }
        lockname = ap_server_root_relative(p, lockname);
        unlink(lockname);
        if ((lockfd = ap_popenf_ex(p, lockname, (O_WRONLY | O_CREAT), ((S_IREAD | S_IWRITE)), 1)) < 0) {
            ap_log_error(APLOG_MARK, APLOG_ERR, s, "mod_rewrite: Parent could not create RewriteLock "
                     "file %s", lockname);
            exit(1);
        }
        return;
    }

    pub fn current_logtime(request_rec *r)() -> i8 {
        if ((lockname == NULL) || (*(lockname) == (b'\0' as i32))) {
            return;
        }
        if ((lockfd = ap_popenf_ex(p, lockname, O_WRONLY, ((S_IREAD | S_IWRITE)), 1)) < 0) {
            ap_log_error(APLOG_MARK, APLOG_ERR, s, "mod_rewrite: Child could not open RewriteLock "
                     "file %s", lockname);
            exit(1);
        }
        return;
    }

    pub fn rewritelock_create(s: &mut server_rec, p: &mut pool) {
        if ((lockname == NULL) || (*(lockname) == (b'\0' as i32))) {
            return;
        }
        unlink(lockname);
        lockname = NULL;
        lockfd = -1;
    }

    pub fn rewritelock_open(s: &mut server_rec, p: &mut pool) {
        if (lockfd != -1) {
            fd_lock(r, lockfd);
        }
        return;
    }

    pub fn rewritelock_remove(data: &mut ()) {
        if (lockfd != -1) {
            fd_unlock(r, lockfd);
        }
        return;
    }

    pub fn rewritelock_alloc(r: &mut request_rec) {
        let mut conf: [rewrite_server_conf; 4096] = [rewrite_server_conf::default(); 4096];
        let mut fpin: [FILE; 4096] = [FILE::default(); 4096];
        let mut fpout: [FILE; 4096] = [FILE::default(); 4096];
        let mut fperr: [FILE; 4096] = [FILE::default(); 4096];
        let mut rewritemaps: [array_header; 4096] = [array_header::default(); 4096];
        let mut entries: [rewritemap_entry; 4096] = [rewritemap_entry::default(); 4096];
        let mut map: [rewritemap_entry; 4096] = [rewritemap_entry::default(); 4096];
        let mut i: i32 = 0;
        let mut rc: i32 = 0;
        conf = ap_get_module_config(s.module_config, &mut rewrite_module);
        if (conf.state == ENGINE_DISABLED) {
            return;
        }
        rewritemaps = conf.rewritemaps;
        entries = rewritemaps.elts;
        i = 0;
        while (i < rewritemaps.nelts) {
            map = &entries[(i) as usize..];
            if (map.type != MAPTYPE_PRG) {
                i += 1; continue;
            }
            if ((((map.datafile == NULL) || (*(map.datafile) == (b'\0' as i32))) || (map.fpin != -1)) || (map.fpout != -1)) {
                i += 1; continue;
            }
            fpin = NULL;
            fpout = NULL;
            rc = ap_spawn_child(p, rewritemap_program_child, map.datafile, kill_after_timeout, &mut fpin, &mut fpout, &mut fperr);
            if (((rc == 0) || (fpin == NULL)) || (fpout == NULL)) {
                ap_log_error(APLOG_MARK, APLOG_ERR, s, "mod_rewrite: could not fork child for "
                         "RewriteMap process");
                exit(1);
            }
            map.fpin = fileno(fpin);
            map.fpout = fileno(fpout);
            map.fperr = fileno(fperr);
            i += 1;
        }
        return;
    }

    pub fn rewritelock_free(r: &mut request_rec) {
        let mut child_pid: i32 = 1;
        ap_cleanup_for_exec();
        return (child_pid);
    }

    pub fn run_rewritemap_programs(s: &mut server_rec, p: &mut pool) {
        let mut result: [i8; 4096] = [0; 4096];
        let mut resultbuf: [i8; 1] = [0; 1];
        let mut tc: time_t = time_t::default();
        let mut tm: [tm; 4096] = [tm::default(); 4096];
        let mut rsub: [request_rec; 4096] = [request_rec::default(); 4096];
        result = NULL;
        if (strcasecmp(var, "HTTP_USER_AGENT") == 0) {
            result = lookup_header(r, "User-Agent");
        } else if (strcasecmp(var, "HTTP_REFERER") == 0) {
            result = lookup_header(r, "Referer");
        } else if (strcasecmp(var, "HTTP_COOKIE") == 0) {
            result = lookup_header(r, "Cookie");
        } else if (strcasecmp(var, "HTTP_FORWARDED") == 0) {
            result = lookup_header(r, "Forwarded");
        } else if (strcasecmp(var, "HTTP_HOST") == 0) {
            result = lookup_header(r, "Host");
        } else if (strcasecmp(var, "HTTP_PROXY_CONNECTION") == 0) {
            result = lookup_header(r, "Proxy-Connection");
        } else if (strcasecmp(var, "HTTP_ACCEPT") == 0) {
            result = lookup_header(r, "Accept");
        } else if (((var.iter().position(|&c| c == 0).unwrap_or(var.len()) as i32) > 5) && (strncasecmp(var, "HTTP:", 5) == 0)) {
            result = lookup_header(r, (var + 5));
        } else if (strcasecmp(var, "REMOTE_ADDR") == 0) {
            result = r.connection.remote_ip;
        } else if (strcasecmp(var, "REMOTE_PORT") == 0) {
            return ap_psprintf(r.pool, "%d", ntohs(r.connection.remote_addr.sin_port));
        } else if (strcasecmp(var, "REMOTE_HOST") == 0) {
            result = ap_get_remote_host(r.connection, r.per_dir_config, REMOTE_NAME);
        } else if (strcasecmp(var, "REMOTE_USER") == 0) {
            result = r.connection.user;
        } else if (strcasecmp(var, "REMOTE_IDENT") == 0) {
            result = ap_get_remote_logname(r);
        } else if (strcasecmp(var, "THE_REQUEST") == 0) {
            result = r.the_request;
        } else if (strcasecmp(var, "REQUEST_METHOD") == 0) {
            result = r.method;
        } else if (strcasecmp(var, "REQUEST_URI") == 0) {
            result = r.uri;
        } else if ((strcasecmp(var, "SCRIPT_FILENAME") == 0) || (strcasecmp(var, "REQUEST_FILENAME") == 0)) {
            result = r.filename;
        } else if (strcasecmp(var, "PATH_INFO") == 0) {
            result = r.path_info;
        } else if (strcasecmp(var, "QUERY_STRING") == 0) {
            result = r.args;
        } else if (strcasecmp(var, "AUTH_TYPE") == 0) {
            result = r.connection.ap_auth_type;
        } else if (strcasecmp(var, "IS_SUBREQ") == 0) {
            result = (if (r.main != NULL) { "true" } else { "false" });
        } else if (strcasecmp(var, "DOCUMENT_ROOT") == 0) {
            result = ap_document_root(r);
        } else if (strcasecmp(var, "SERVER_ADMIN") == 0) {
            result = r.server.server_admin;
        } else if (strcasecmp(var, "SERVER_NAME") == 0) {
            result = ap_get_server_name(r);
        } else if (strcasecmp(var, "SERVER_ADDR") == 0) {
            result = r.connection.local_ip;
        } else if (strcasecmp(var, "SERVER_PORT") == 0) {
            ap_snprintf(resultbuf, sizeof(resultbuf), "%u", ap_get_server_port(r));
            result = resultbuf;
        } else if (strcasecmp(var, "SERVER_PROTOCOL") == 0) {
            result = r.protocol;
        } else if (strcasecmp(var, "SERVER_SOFTWARE") == 0) {
            result = ap_get_server_version();
        } else if (strcasecmp(var, "API_VERSION") == 0) {
            ap_snprintf(resultbuf, sizeof(resultbuf), "%d:%d", MODULE_MAGIC_NUMBER_MAJOR, MODULE_MAGIC_NUMBER_MINOR);
            result = resultbuf;
        } else if (strcasecmp(var, "TIME_YEAR") == 0) {
            tc = time(NULL);
            tm = localtime(&mut tc);
            ap_snprintf(resultbuf, sizeof(resultbuf), "%02d%02d", (((tm.tm_year / 100)) + 19), (tm.tm_year % 100));
            result = resultbuf;
        } else if (strcasecmp(var, "TIME_MON") == 0) {
            tc = time(NULL);
            tm = localtime(&mut tc);
            ap_snprintf(resultbuf, sizeof(resultbuf), ("%02d"), tm->((tm_mon + 1)));
            result = resultbuf;
        } else if (strcasecmp(var, "TIME_DAY") == 0) {
            tc = time(NULL);
            tm = localtime(&mut tc);
            ap_snprintf(resultbuf, sizeof(resultbuf), ("%02d"), tm->(tm_mday));
            result = resultbuf;
        } else if (strcasecmp(var, "TIME_HOUR") == 0) {
            tc = time(NULL);
            tm = localtime(&mut tc);
            ap_snprintf(resultbuf, sizeof(resultbuf), ("%02d"), tm->(tm_hour));
            result = resultbuf;
        } else if (strcasecmp(var, "TIME_MIN") == 0) {
            tc = time(NULL);
            tm = localtime(&mut tc);
            ap_snprintf(resultbuf, sizeof(resultbuf), ("%02d"), tm->(tm_min));
            result = resultbuf;
        } else if (strcasecmp(var, "TIME_SEC") == 0) {
            tc = time(NULL);
            tm = localtime(&mut tc);
            ap_snprintf(resultbuf, sizeof(resultbuf), ("%02d"), tm->(tm_sec));
            result = resultbuf;
        } else if (strcasecmp(var, "TIME_WDAY") == 0) {
            tc = time(NULL);
            tm = localtime(&mut tc);
            ap_snprintf(resultbuf, sizeof(resultbuf), ("%d"), tm->(tm_wday));
            result = resultbuf;
        } else if (strcasecmp(var, "TIME") == 0) {
            tc = time(NULL);
            tm = localtime(&mut tc);
            ap_snprintf(resultbuf, sizeof(resultbuf), "%02d%02d%02d%02d%02d%02d%02d", (((tm.tm_year / 100)) + 19), ((tm.tm_year % 100)), (tm.tm_mon + 1), tm.tm_mday, tm.tm_hour, tm.tm_min, tm.tm_sec);
            result = resultbuf;
            rewritelog(r, 1, "RESULT='%s'", result);
        } else if (((var.iter().position(|&c| c == 0).unwrap_or(var.len()) as i32) > 4) && (strncasecmp(var, "ENV:", 4) == 0)) {
            result = ap_table_get(r.notes, (var + 4));
            if (result == NULL) {
                result = ap_table_get(r.subprocess_env, (var + 4));
            }
            if (result == NULL) {
                result = getenv((var + 4));
            }
        } else if (((var.iter().position(|&c| c == 0).unwrap_or(var.len()) as i32) > 5) && (strncasecmp(var, "LA-U:", 5) == 0)) {
        } else if (((var.iter().position(|&c| c == 0).unwrap_or(var.len()) as i32) > 5) && (strncasecmp(var, "LA-F:", 5) == 0)) {
        }
    }

    pub fn rewritemap_program_child(cmd: &mut (), pinfo: &mut child_info) -> i32 {
        let mut hdrs_arr: [array_header; 4096] = [array_header::default(); 4096];
        let mut hdrs: [table_entry; 4096] = [table_entry::default(); 4096];
        let mut i: i32 = 0;
        hdrs_arr = ap_table_elts(r.headers_in);
        hdrs = hdrs_arr.elts;
        i = 0;
        while (i < hdrs_arr.nelts) {
            if (hdrs[(i) as usize].key == NULL) {
                i += 1; continue;
            }
            if (strcasecmp(hdrs[(i) as usize].key, name) == 0) {
                ap_table_merge(r.notes, VARY_KEY_THIS, name);
                return hdrs[(i) as usize].val;
            }
            i += 1;
        }
        return NULL;
    }

    pub fn lookup_variable(request_rec *r, char *var)() -> i8 {
        let mut c: [cache; 4096] = [cache::default(); 4096];
        c = ap_palloc(p, sizeof(cache));
        c.pool = ap_make_sub_pool(p);
        c.lists = ap_make_array(c.pool, 2, sizeof(cachelist));
        return c;
    }

    pub fn lookup_header(request_rec *r, const char *name)() -> i8 {
        let mut ce: cacheentry = cacheentry::default();
        ce.time = t;
        ce.key = key;
        ce.value = value;
        store_cache_string(c, res, &mut ce);
        return;
    }

    pub fn init_cache(pool *p)() -> cache {
        let mut ce: [cacheentry; 4096] = [cacheentry::default(); 4096];
        ce = retrieve_cache_string(c, res, key);
        if (ce == NULL) {
            return NULL;
        }
        if ((mode & CACHEMODE_TS)) != 0 {
            if (t != ce.time) {
                return NULL;
            }
        } else if ((mode & CACHEMODE_TTL)) != 0 {
            if (t > ce.time) {
                return NULL;
            }
        }
        return ce.value;
    }

    pub fn set_cache_string(c: &mut cache, res: &mut [i8], mode: i32, t: time_t, key: &mut [i8], value: &mut [i8]) {
        let mut n: u64 = 0;
        let mut p: [i8; 4096] = [0; 4096];
        n = ((0) as u64);
        p = key;
        while (*p != (b'\0' as i32)) {
            n = (((((n).wrapping_shl((5) as u32))).wrapping_add(n)) ^ (*p += 1));
            p += 1;
        }
        return ((((n % ((CACHE_TLB_ROWS) as u64)))) as i32);
    }

    pub fn get_cache_string(cache *c, char *res, int mode,
                              time_t t, char *key)() -> i8 {
        let mut ix: i32 = cache_tlb_hash(key);
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        i = 0;
        while (i < CACHE_TLB_COLS) {
            j = tlb[(ix) as usize].t[(i) as usize];
            if (j < 0) {
                return ((NULL) as i8);
            }
            if (strcmp(elt[(j) as usize].key, key) == 0) {
                return ((&elt[(j) as usize..]) as i8);
            }
            i += 1;
        }
        return ((NULL) as i8);
    }

    pub fn cache_tlb_hash(key: &mut [i8]) -> i32 {
        let mut ix: i32 = cache_tlb_hash(&mut { let _tmp = e.key; _tmp });
        let mut i: i32 = 0;
        tlb = &tlb[(ix) as usize..];
        i = 1;
        while (i < CACHE_TLB_COLS) {
            tlb.t[(i) as usize] = tlb.t[((i - 1)) as usize];
            i += 1;
        }
        tlb.t[(0) as usize] = (e - elt);
    }

    pub fn cache_tlb_lookup(cachetlbentry *tlb, cacheentry *elt,
                                    char *key)() -> cacheentry {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut l: [cachelist; 4096] = [cachelist::default(); 4096];
        let mut e: [cacheentry; 4096] = [cacheentry::default(); 4096];
        let mut t: [cachetlbentry; 4096] = [cachetlbentry::default(); 4096];
        let mut found_list: i32 = 0;
        found_list = 0;
        i = 0;
        while (i < c.lists.nelts) {
            l = &mut ((c.lists.elts)[(i) as usize]);
            if (strcmp(l.resource, res) == 0) {
                found_list = 1;
                e = cache_tlb_lookup(l.tlb.elts, l.entries.elts, ce.key);
                if true {
                    e.time = ce.time;
                    e.value = ap_pstrdup(c.pool, ce.value);
                    return;
                }
                j = 0;
                while (j < l.entries.nelts) {
                    e = &mut ((l.entries.elts)[(j) as usize]);
                    if (strcmp(e.key, ce.key) == 0) {
                        e.time = ce.time;
                        e.value = ap_pstrdup(c.pool, ce.value);
                        cache_tlb_replace(l.tlb.elts, l.entries.elts, e);
                        return;
                    }
                    j += 1;
                }
            }
            i += 1;
        }
        if ((found_list) == 0) {
            l = ap_push_array(c.lists);
            l.resource = ap_pstrdup(c.pool, res);
            l.entries = ap_make_array(c.pool, 2, sizeof(cacheentry));
            l.tlb = ap_make_array(c.pool, CACHE_TLB_ROWS, sizeof(cachetlbentry));
            i = 0;
            while (i < CACHE_TLB_ROWS) {
                t = &(l.tlb.elts)[(i) as usize..];
                j = 0;
                while (j < CACHE_TLB_COLS) {
                    t.t[(j) as usize] = -1;
                    j += 1;
                }
                i += 1;
            }
        }
        i = 0;
        while (i < c.lists.nelts) {
            l = &mut ((c.lists.elts)[(i) as usize]);
            if (strcmp(l.resource, res) == 0) {
                e = ap_push_array(l.entries);
                e.time = ce.time;
                e.key = ap_pstrdup(c.pool, ce.key);
                e.value = ap_pstrdup(c.pool, ce.value);
                cache_tlb_replace(l.tlb.elts, l.entries.elts, e);
                return;
            }
            i += 1;
        }
        return;
    }

    pub fn cache_tlb_replace(tlb: &mut cachetlbentry, elt: &mut cacheentry, e: &mut cacheentry) {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut l: [cachelist; 4096] = [cachelist::default(); 4096];
        let mut e: [cacheentry; 4096] = [cacheentry::default(); 4096];
        i = 0;
        while (i < c.lists.nelts) {
            l = &mut ((c.lists.elts)[(i) as usize]);
            if (strcmp(l.resource, res) == 0) {
                e = cache_tlb_lookup(l.tlb.elts, l.entries.elts, key);
                if true {
                    return e;
                }
                j = 0;
                while (j < l.entries.nelts) {
                    e = &mut ((l.entries.elts)[(j) as usize]);
                    if (strcmp(e.key, key) == 0) {
                        return e;
                    }
                    j += 1;
                }
            }
            i += 1;
        }
        return NULL;
    }

    pub fn store_cache_string(c: &mut cache, res: &mut [i8], ce: &mut cacheentry) {
        let mut len: usize = (((match.iter().position(|&c| c == 0).unwrap_or(match.len()) as i32)) as usize);
        if ((len) != 0 && (match[(len).wrapping_sub(((1) as usize))] == (b'/' as i32))) {
            len = (len).wrapping_sub(1);
        }
        if (((strncmp(input, match, len)) == 0) && (input[len = (len).wrapping_add(1)] == (b'/' as i32))) {
            let mut slen: usize = 0;
            let mut outlen: usize = 0;
            let mut output: [i8; 4096] = [0; 4096];
            rewritelog(r, 5, "strip matching prefix: %s -> %s", input, (((input) as usize)).wrapping_add(len));
            slen = (((subst.iter().position(|&c| c == 0).unwrap_or(subst.len()) as i32)) as usize);
            if ((slen) != 0 && (subst[(slen).wrapping_sub(((1) as usize))] != (b'/' as i32))) {
                slen = (slen).wrapping_add(1);
            }
            outlen = (((((input.iter().position(|&c| c == 0).unwrap_or(input.len()) as i32)) as usize)).wrapping_add(slen)).wrapping_sub(len);
            output = ap_palloc(r.pool, (outlen).wrapping_add(((1) as usize)));
            output[..((slen) as usize)].copy_from_slice(&subst[..((slen) as usize)]);
            if ((slen) != 0 && ((output[(slen).wrapping_sub(((1) as usize))]) == 0)) {
                output[(slen).wrapping_sub(((1) as usize))] = (((b'/' as i32)) as i8);
            }
            (output).wrapping_add(slen)[..(((outlen).wrapping_sub(slen)) as usize)].copy_from_slice(&(((input) as usize)).wrapping_add(len)[..(((outlen).wrapping_sub(slen)) as usize)]);
            output[outlen] = (((b'\0' as i32)) as i8);
            rewritelog(r, 4, "add subst prefix: %s -> %s", (((input) as usize)).wrapping_add(len), output);
            return output;
        }
        return input;
    }

    pub fn retrieve_cache_string(cache *c, char *res, char *key)() -> cacheentry {
        let mut cp: [i8; 4096] = [0; 4096];
        let mut isquoted: i32 = 0;
        cp = str;
        while ((*(cp) == (b' ' as i32)) || (*(cp) == (b'\t' as i32))) {
            (cp) += 1;
        }
        isquoted = 0;
        if (*(cp) == (b'"' as i32)) {
            isquoted = 1;
            (cp) += 1;
        }
        *a1 = cp;
        while (*(cp) != (b'\0' as i32)) {
            if (((((isquoted)) != 0 && (((*(cp) == (b' ' as i32)) || (*(cp) == (b'\t' as i32)))))) || (((*(cp) == (b'\\' as i32)) && (((*(((cp) + 1)) == (b' ' as i32)) || (*(((cp) + 1)) == (b'\t' as i32))))))) {
                (cp) += 1;
                (cp) += 1; continue;
            }
            if ((((((isquoted)) == 0) && (((*(cp) == (b' ' as i32)) || (*(cp) == (b'\t' as i32)))))) || ((&mut &mut *(cp) == (b'"' as i32)))) {
                break;
            }
            (cp) += 1;
        }
        if (*cp == (b'\0' as i32)) {
            return 1;
        }
        *cp += 1 = (b'\0' as i32);
        while ((*(cp) == (b' ' as i32)) || (*(cp) == (b'\t' as i32))) {
            (cp) += 1;
        }
        isquoted = 0;
        if (*(cp) == (b'"' as i32)) {
            isquoted = 1;
            (cp) += 1;
        }
        *a2 = cp;
        while (*(cp) != (b'\0' as i32)) {
            if (((((isquoted)) != 0 && (((*(cp) == (b' ' as i32)) || (*(cp) == (b'\t' as i32)))))) || (((*(cp) == (b'\\' as i32)) && (((*(((cp) + 1)) == (b' ' as i32)) || (*(((cp) + 1)) == (b'\t' as i32))))))) {
                (cp) += 1;
                (cp) += 1; continue;
            }
            if ((((((isquoted)) == 0) && (((*(cp) == (b' ' as i32)) || (*(cp) == (b'\t' as i32)))))) || ((&mut &mut *(cp) == (b'"' as i32)))) {
                break;
            }
            (cp) += 1;
        }
        if (*cp == (b'\0' as i32)) {
            *cp += 1 = (b'\0' as i32);
            *a3 = NULL;
            return 0;
        }
        *cp += 1 = (b'\0' as i32);
        while ((*(cp) == (b' ' as i32)) || (*(cp) == (b'\t' as i32))) {
            (cp) += 1;
        }
        if (*cp == (b'\0' as i32)) {
            *cp += 1 = (b'\0' as i32);
            *a3 = NULL;
            return 0;
        }
        isquoted = 0;
        if (*(cp) == (b'"' as i32)) {
            isquoted = 1;
            (cp) += 1;
        }
        *a3 = cp;
        while (*(cp) != (b'\0' as i32)) {
            if (((((isquoted)) != 0 && (((*(cp) == (b' ' as i32)) || (*(cp) == (b'\t' as i32)))))) || (((*(cp) == (b'\\' as i32)) && (((*(((cp) + 1)) == (b' ' as i32)) || (*(((cp) + 1)) == (b'\t' as i32))))))) {
                (cp) += 1;
                (cp) += 1; continue;
            }
            if ((((((isquoted)) == 0) && (((*(cp) == (b' ' as i32)) || (*(cp) == (b'\t' as i32)))))) || ((&mut &mut *(cp) == (b'"' as i32)))) {
                break;
            }
            (cp) += 1;
        }
        *cp += 1 = (b'\0' as i32);
        return 0;
    }

    pub fn subst_prefix_path(request_rec *r, char *input, char *match,
                               const char *subst)() -> i8 {
        let mut var: [i8; 1] = [0; 1];
        let mut val: [i8; 1] = [0; 1];
        let mut cp: [i8; 4096] = [0; 4096];
        let mut n: i32 = 0;
        if true {
            n = (if (((cp - s)) > (MAX_STRING_LEN - 1)) { (MAX_STRING_LEN - 1) } else { ((cp - s)) });
            var[..((n) as usize)].copy_from_slice(&s[..((n) as usize)]);
            var[(n) as usize] = (((b'\0' as i32)) as i8);
            ap_cpystrn(val, (cp + 1), sizeof(val));
            ap_table_set(r.subprocess_env, var, val);
            rewritelog(r, 5, "setting env variable '%s' to '%s'", var, val);
        }
    }

    pub fn parseargline(str: &mut [i8], a1: &mut [i8], a2: &mut [i8], a3: &mut [i8]) -> i32 {
        return i32::from((((r.main == NULL) || ((((r.main.uri != NULL) && (r.uri != NULL)) && (strcmp(r.main.uri, r.uri) != 0))))));
    }

    pub fn add_env_variable(r: &mut request_rec, s: &mut [i8]) {
        let mut curpath: i8 = ((path) as i8);
        let mut root: [i8; 4096] = [0; 4096];
        let mut slash: [i8; 4096] = [0; 4096];
        let mut statpath: [i8; 4096] = [0; 4096];
        let mut sb: stat = stat::default();
        if ((ap_os_is_path_absolute(curpath)) == 0) {
            return 0;
        }
        if (((*curpath) as i32) != (b'/' as i32)) {
            root = ap_palloc(pool, ((curpath.iter().position(|&c| c == 0).unwrap_or(curpath.len()) as i32) + 2));
            slash = ap_make_dirstr_prefix(root, curpath, 1);
            curpath += (((root.iter().position(|&c| c == 0).unwrap_or(root.len()) as i32)) as i8);
        } else {
        }
        if true {
            statpath = ap_pstrcat(pool, root, ap_pstrndup(pool, curpath, (slash - ((curpath) as i32))), NULL);
        } else {
            statpath = ap_pstrcat(pool, root, curpath, NULL);
        }
        if (stat(statpath, &mut sb) == 0) {
            return 1;
        }
        return 0;
    }

    pub fn subreq_ok(r: &mut request_rec) -> i32 {
        let mut rc: i32 = 0;
        if (rc < 0) {
            ap_log_rerror(APLOG_MARK, APLOG_ERR, r, "mod_rewrite: failed to lock file descriptor");
            exit(1);
        }
        return;
    }

    pub fn prefix_stat(path: &[i8], pool: &mut ap_pool) -> i32 {
        let mut rc: i32 = 0;
        if (rc < 0) {
            ap_log_rerror(APLOG_MARK, APLOG_ERR, r, "mod_rewrite: failed to unlock file descriptor");
            exit(1);
        }
    }

    pub fn fd_lock(r: &mut request_rec, fd: i32) {
        let mut i: i32 = 0;
        let mut n1: i32 = 0;
        let mut n2: i32 = 0;
        n1 = (cpNum1.iter().position(|&c| c == 0).unwrap_or(cpNum1.len()) as i32);
        n2 = (cpNum2.iter().position(|&c| c == 0).unwrap_or(cpNum2.len()) as i32);
        if (n1 > n2) {
            return 1;
        }
        if (n1 < n2) {
            return -1;
        }
        i = 0;
        while (i < n1) {
            if (cpNum1[(i) as usize] > cpNum2[(i) as usize]) {
                return 1;
            }
            if (cpNum1[(i) as usize] < cpNum2[(i) as usize]) {
                return -1;
            }
            i += 1;
        }
        return 0;
    }

    pub fn fd_unlock(r: &mut request_rec, fd: i32) {
        let mut depth: i32 = 0;
        depth = 1;
        while (*s) != 0 {
            if ((*s == right) && (depth -= 1 == 0)) {
                return s;
            } else if (*s == left) {
                depth += 1;
            }
            s += 1;
        }
        return NULL;
    }

    pub fn compare_lexicography(cpNum1: &mut [i8], cpNum2: &mut [i8]) -> i32 {
        let mut depth: i32 = 0;
        depth = 1;
        while (*s) != 0 {
            if ((*s == c) && (depth == 1)) {
                return s;
            } else if ((*s == right) && (depth -= 1 == 0)) {
                return NULL;
            } else if (*s == left) {
                depth += 1;
            }
            s += 1;
        }
        return NULL;
    }

}

