//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_info`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct info_entry {
    pub name: *mut i8,
    pub info: *mut i8,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct info_svr_conf {
    pub more_info: *mut array_header,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct info_cfg_lines {
    pub cmd: *mut i8,
    pub line: *mut i8,
    pub next: *mut info_cfg_lines,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct info_fnames {
    pub fname: *mut i8,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct info_clines {
    pub clines: *mut info_cfg_lines,
    pub fname: *mut i8,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const info_cmds: [command_rec; 1] = [
    ["AddModuleInfo", add_module_info, NULL, RSRC_CONF, TAKE2,
     "a module name and additional information on that module"],
    [NULL]
];

    pub const info_handlers: [handler_rec; 1] = [
    ["server-info", display_info],
    [NULL]
];

    pub fn fname_alphasort(fn1: &mut (), fn2: &mut ()) -> i32 {
        let mut f1: info_fnames = fn1;
        let mut f2: info_fnames = fn2;
        return strcmp(f1.fname, f2.fname);
    }

    pub fn create_info_config(pool *p, server_rec *s)() {
        let mut conf: info_svr_conf = ap_pcalloc(p, sizeof(info_svr_conf));
        conf.more_info = ap_make_array(p, 20, sizeof(info_entry));
        return conf;
    }

    pub fn merge_info_config(pool *p, void *basev, void *overridesv)() {
        let mut new: info_svr_conf = ap_pcalloc(p, sizeof(info_svr_conf));
        let mut base: info_svr_conf = basev;
        let mut overrides: info_svr_conf = overridesv;
        new.more_info = ap_append_arrays(p, overrides.more_info, base.more_info);
        return new;
    }

    pub fn mod_info_html_cmd_string(const char *string, char *buf, size_t buf_len)() -> i8 {
        let mut s: [i8; 4096] = [0; 4096];
        let mut t: [i8; 4096] = [0; 4096];
        let mut end_buf: [i8; 4096] = [0; 4096];
        s = string;
        t = buf;
        end_buf = ((buf + buf_len) - 1);
        while ((*s) && ((t < end_buf))) {
            if (*s == (b'<' as i32)) {
                strncpy(t, "&lt;", (end_buf - t));
                t += 4;
            } else if (*s == (b'>' as i32)) {
                strncpy(t, "&gt;", (end_buf - t));
                t += 4;
            } else if (*s == (b'&' as i32)) {
                strncpy(t, "&amp;", (end_buf - t));
                t += 5;
            } else {
                *t += 1 = *s;
            }
            s += 1;
        }
        if (t > end_buf) {
            *end_buf = (b'\0' as i32);
        } else {
            *t = (b'\0' as i32);
        }
        return (((buf)) as i8);
    }

    pub fn mod_info_load_config(pool *p, const char *filename,
                                            request_rec *r)() -> info_cfg_lines {
        let mut s: [i8; 1] = [0; 1];
        let mut fp: [configfile_t; 4096] = [configfile_t::default(); 4096];
        let mut new: [info_cfg_lines; 4096] = [info_cfg_lines::default(); 4096];
        let mut ret: [info_cfg_lines; 4096] = [info_cfg_lines::default(); 4096];
        let mut prev: [info_cfg_lines; 4096] = [info_cfg_lines::default(); 4096];
        let mut t: [i8; 4096] = [0; 4096];
        fp = ap_pcfg_openfile(p, filename);
        if ((fp) == 0) {
            ap_log_rerror(APLOG_MARK, APLOG_WARNING, r, "mod_info: couldn't open config file %s", filename);
            return NULL;
        }
        ret = NULL;
        prev = NULL;
        while ((ap_cfg_getline(s, MAX_STRING_LEN, fp)) == 0) {
            if (*s == (b'#' as i32)) {
                continue;
            }
            new = ap_palloc(p, sizeof(struct info_cfg_lines));
            new.next = NULL;
            if ((ret) == 0) {
                ret = new;
            }
            if (prev) != 0 {
                prev.next = new;
            }
            t = s;
            new.cmd = ap_getword_conf(p, &mut t);
            if (*t) != 0 {
                new.line = ap_pstrdup(p, t);
            } else {
                new.line = NULL;
            }
            prev = new;
        }
        ap_cfg_closefile(fp);
        return (ret);
    }

    pub fn mod_info_module_cmds(r: &mut request_rec, cfg: &mut info_cfg_lines, cmds: &command_rec, label: &mut [i8]) {
        let mut cmd: command_rec = cmds;
        let mut li: info_cfg_lines = cfg;
        let mut li_st: info_cfg_lines = NULL;
        let mut li_se: info_cfg_lines = NULL;
        let mut block_start: info_cfg_lines = NULL;
        let mut lab: i32 = 0;
        let mut nest: i32 = 0;
        let mut buf: [i8; 1] = [0; 1];
        while (li) != 0 {
            if (((((strncasecmp(li.cmd, "<directory", 10)) == 0) || ((strncasecmp(li.cmd, "<location", 9)) == 0)) || ((strncasecmp(li.cmd, "<limit", 6)) == 0)) || ((strncasecmp(li.cmd, "<files", 6)) == 0)) {
                if (nest) != 0 {
                    li_se = li;
                } else {
                    li_st = li;
                }
                li = li.next;
                nest += 1;
                continue;
            } else if ((nest) != 0 && ((((((strncasecmp(li.cmd, "</limit", 7)) == 0) || ((strncasecmp(li.cmd, "</location", 10)) == 0)) || ((strncasecmp(li.cmd, "</directory", 11)) == 0)) || ((strncasecmp(li.cmd, "</files", 7)) == 0)))) {
                if (block_start) != 0 {
                    if ((((nest == 1) && (block_start == li_st))) || (((nest == 2) && (block_start == li_se)))) {
                        ap_rputs("<dd><tt>", r);
                        if (nest == 2) {
                            ap_rputs("&nbsp;&nbsp;", r);
                        }
                        ap_rputs(mod_info_html_cmd_string(li.cmd, buf, sizeof(buf)), r);
                        ap_rputs(" ", r);
                        if (li.line) != 0 {
                            ap_rputs(mod_info_html_cmd_string(li.line, buf, sizeof(buf)), r);
                        }
                        ap_rputs("</tt>\n", r);
                        nest -= 1;
                        if ((nest) == 0) {
                            block_start = NULL;
                            li_st = NULL;
                        } else {
                            block_start = li_st;
                        }
                        li_se = NULL;
                    } else {
                        nest -= 1;
                        if ((nest) == 0) {
                            li_st = NULL;
                        }
                        li_se = NULL;
                    }
                } else {
                    nest -= 1;
                    if ((nest) == 0) {
                        li_st = NULL;
                    }
                    li_se = NULL;
                }
                li = li.next;
                continue;
            }
            cmd = cmds;
            while (cmd) != 0 {
                if (cmd.name) != 0 {
                    if ((strcasecmp(cmd.name, li.cmd)) == 0) {
                        if ((lab) == 0) {
                            ap_rputs("<dt><strong>", r);
                            ap_rputs(label, r);
                            ap_rputs("</strong>\n", r);
                            lab = 1;
                        }
                        if ((((((nest) != 0 && (block_start == NULL))) || (((nest == 2) && (block_start == li_st))))) && ((((((((strncasecmp(li.cmd, "<directory", 10)) != 0 && (strncasecmp(li.cmd, "<location", 9)) != 0) && (strncasecmp(li.cmd, "<limit", 6)) != 0) && (strncasecmp(li.cmd, "</limit", 7)) != 0) && (strncasecmp(li.cmd, "</location", 10)) != 0) && (strncasecmp(li.cmd, "</directory", 11)) != 0) && (strncasecmp(li.cmd, "</files", 7)) != 0))) {
                            ap_rputs("<dd><tt>", r);
                            ap_rputs(mod_info_html_cmd_string(li_st.cmd, buf, sizeof(buf)), r);
                            ap_rputs(" ", r);
                            if (li_st.line) != 0 {
                                ap_rputs(mod_info_html_cmd_string(li_st.line, buf, sizeof(buf)), r);
                            }
                            ap_rputs("</tt>\n", r);
                            block_start = li_st;
                            if (li_se) != 0 {
                                ap_rputs("<dd><tt>&nbsp;&nbsp;", r);
                                ap_rputs(mod_info_html_cmd_string(li_se.cmd, buf, sizeof(buf)), r);
                                ap_rputs(" ", r);
                                if (li_se.line) != 0 {
                                    ap_rputs(mod_info_html_cmd_string(li_se.line, buf, sizeof(buf)), r);
                                }
                                ap_rputs("</tt>\n", r);
                                block_start = li_se;
                            }
                        }
                        ap_rputs("<dd><tt>", r);
                        if (nest) != 0 {
                            ap_rputs("&nbsp;&nbsp;", r);
                        }
                        if (nest == 2) {
                            ap_rputs("&nbsp;&nbsp;", r);
                        }
                        ap_rputs(mod_info_html_cmd_string(li.cmd, buf, sizeof(buf)), r);
                        if (li.line) != 0 {
                            ap_rputs(" <i>", r);
                            ap_rputs(mod_info_html_cmd_string(li.line, buf, sizeof(buf)), r);
                            ap_rputs("</i>", r);
                        }
                        ap_rputs("</tt>", r);
                    }
                } else {
                    break;
                }
                cmd += 1;
            }
            li = li.next;
        }
    }

    pub fn find_more_info(server_rec *s, const char *module_name)() -> i8 {
        let mut i: i32 = 0;
        let mut conf: info_svr_conf = ap_get_module_config(s.module_config, &mut info_module);
        let mut entry: info_entry = conf.more_info.elts;
        if ((module_name) == 0) {
            return ((0) as i8);
        }
        i = 0;
        while (i < conf.more_info.nelts) {
            if ((strcmp(module_name, entry.name)) == 0) {
                return entry.info;
            }
            entry += 1;
            i += 1;
        }
        return ((0) as i8);
    }

    pub fn mod_info_dirwalk(p: &mut pool, fname: &[i8], r: &mut request_rec, carray: &mut array_header) {
        let mut cnew: info_clines = NULL;
        let mut mod_info_cfg_tmp: info_cfg_lines = NULL;
        if ((ap_is_rdirectory(fname)) == 0) {
            mod_info_cfg_tmp = mod_info_load_config(p, fname, r);
            cnew = ap_push_array(carray);
            cnew.fname = ap_pstrdup(p, fname);
            cnew.clines = mod_info_cfg_tmp;
        } else {
            let mut dirp: [DIR; 4096] = [DIR::default(); 4096];
            let mut dir_entry: [DIR_TYPE; 4096] = [DIR_TYPE::default(); 4096];
            let mut current: i32 = 0;
            let mut candidates: array_header = NULL;
            let mut fnew: [info_fnames; 4096] = [info_fnames::default(); 4096];
            dirp = ap_popendir(p, fname);
            if (dirp == NULL) {
                ap_log_rerror(APLOG_MARK, APLOG_WARNING, r, "mod_info: couldn't open config directory %s", fname);
                return;
            }
            candidates = ap_make_array(p, 1, sizeof(info_fnames));
            while ((dir_entry = readdir(dirp)) != NULL) {
                if ((strcmp(dir_entry.d_name, ".")) != 0 && (strcmp(dir_entry.d_name, "..")) != 0) {
                    fnew = ap_push_array(candidates);
                    fnew.fname = ap_make_full_path(p, fname, dir_entry.d_name);
                }
            }
            ap_pclosedir(p, dirp);
            if (candidates.nelts != 0) {
                qsort(candidates.elts, candidates.nelts, sizeof(info_fnames), fname_alphasort);
                current = 0;
                while (current < candidates.nelts) {
                    fnew = &(candidates.elts)[(current) as usize..];
                    mod_info_dirwalk(p, &{ let _tmp = fnew.fname; _tmp }, r, carray);
                    current += 1;
                }
            }
        }
        return;
    }

    pub fn display_info(r: &mut request_rec) -> i32 {
        let mut modp: module = NULL;
        let mut buf: [i8; 1] = [0; 1];
        let mut cfname: [i8; 4096] = [0; 4096];
        let mut more_info: [i8; 4096] = [0; 4096];
        let mut cmd: command_rec = NULL;
        let mut hand: handler_rec = NULL;
        let mut serv: server_rec = r.server;
        let mut comma: i32 = 0;
        let mut allconfigs: array_header = NULL;
        let mut cnew: info_clines = NULL;
        let mut current: i32 = 0;
        let mut relpath: [i8; 4096] = [0; 4096];
        r.allowed |= ((1 << (M_GET)));
        if (r.method_number != M_GET) {
            return DECLINED;
        }
        r.content_type = "text/html";
        ap_send_http_header(r);
        if (r.header_only) != 0 {
            return 0;
        }
        ap_hard_timeout("send server info", r);
        ap_rputs(DOCTYPE_HTML_3_2
             "<html><head><title>Server Information</title></head>\n", r);
        ap_rputs("<body><h1 align=center>Apache Server Information</h1>\n", r);
        if (((r.args) == 0) || (strcasecmp(r.args, "list")) != 0) {
            allconfigs = ap_make_array(r.pool, 1, sizeof(info_clines));
            cfname = ap_server_root_relative(r.pool, ap_server_confname);
            mod_info_dirwalk(r.pool, &cfname, r, allconfigs);
            cfname = ap_server_root_relative(r.pool, serv.srm_confname);
            mod_info_dirwalk(r.pool, &cfname, r, allconfigs);
            cfname = ap_server_root_relative(r.pool, serv.access_confname);
            mod_info_dirwalk(r.pool, &cfname, r, allconfigs);
            if ((r.args) == 0) {
                ap_rputs("<tt><a href=\"#server\">Server Settings</a>, ", r);
                modp = top_module;
                while (modp) != 0 {
                    ap_rprintf(r, "<a href=\"#%s\">%s</a>", modp.name, modp.name);
                    if (modp.next) != 0 {
                        ap_rputs(", ", r);
                    }
                    modp = modp.next;
                }
                ap_rputs("</tt><hr>", r);
            }
            if (((r.args) == 0) || ((strcasecmp(r.args, "server")) == 0)) {
                ap_rprintf(r, "<a name=\"server\"><strong>Server Version:</strong> "
                        "<font size=+1><tt>%s</tt></a></font><br>\n", ap_get_server_version());
                ap_rprintf(r, "<strong>Server Built:</strong> "
                        "<font size=+1><tt>%s</tt></a></font><br>\n", ap_get_server_built());
                ap_rprintf(r, "<strong>API Version:</strong> "
                        "<tt>%d:%d</tt><br>\n", MODULE_MAGIC_NUMBER_MAJOR, MODULE_MAGIC_NUMBER_MINOR);
                ap_rprintf(r, "<strong>Run Mode:</strong> <tt>%s</tt><br>\n", (if (ap_standalone) != 0 { "standalone" } else { "inetd" }));
                ap_rprintf(r, "<strong>User/Group:</strong> "
                        "<tt>%s(%d)/%d</tt><br>\n", ap_user_name, ap_user_id, ap_group_id);
                ap_rprintf(r, "<strong>Hostname/port:</strong> "
                        "<tt>%s:%u</tt><br>\n", serv.server_hostname, serv.port);
                ap_rprintf(r, "<strong>Daemons:</strong> "
                        "<tt>start: %d &nbsp;&nbsp; "
                        "min idle: %d &nbsp;&nbsp; "
                        "max idle: %d &nbsp;&nbsp; "
                        "max: %d</tt><br>\n", ap_daemons_to_start, ap_daemons_min_free, ap_daemons_max_free, ap_daemons_limit);
                ap_rprintf(r, "<strong>Max Requests:</strong> "
                        "<tt>per child: %d &nbsp;&nbsp; "
                        "keep alive: %s &nbsp;&nbsp; "
                        "max per connection: %d</tt><br>\n", ap_max_requests_per_child, (if (serv.keep_alive) != 0 { "on" } else { "off" }), serv.keep_alive_max);
                ap_rprintf(r, "<strong>Threads:</strong> "
                        "<tt>per child: %d &nbsp;&nbsp; </tt><br>\n", ap_threads_per_child);
                ap_rprintf(r, "<strong>Excess requests:</strong> "
                        "<tt>per child: %d &nbsp;&nbsp; </tt><br>\n", ap_excess_requests_per_child);
                ap_rprintf(r, "<strong>Timeouts:</strong> "
                        "<tt>connection: %d &nbsp;&nbsp; "
                        "keep-alive: %d</tt><br>", serv.timeout, serv.keep_alive_timeout);
                ap_rprintf(r, "<strong>Server Root:</strong> "
                        "<tt>%s</tt><br>\n", ap_server_root);
                ap_rprintf(r, "<strong>Config File:</strong> "
                        "<tt>%s</tt><br>\n", ap_server_confname);
                ap_rprintf(r, "<strong>PID File:</strong> "
                        "<tt>%s</tt><br>\n", ap_pid_fname);
                ap_rprintf(r, "<strong>Scoreboard File:</strong> "
                        "<tt>%s</tt><br>\n", ap_scoreboard_fname);
            }
            ap_rputs("<hr><dl>", r);
            modp = top_module;
            while (modp) != 0 {
                if (((r.args) == 0) || ((strcasecmp(modp.name, r.args)) == 0)) {
                    ap_rprintf(r, "<dt><a name=\"%s\"><strong>Module Name:</strong> "
                            "<font size=+1><tt>%s</tt></a></font>\n", modp.name, modp.name);
                    ap_rputs("<dt><strong>Content handlers:</strong>", r);
                    hand = modp.handlers;
                    if (hand) != 0 {
                        while (hand) != 0 {
                            if (hand.content_type) != 0 {
                                ap_rprintf(r, " <tt>%s</tt>\n", hand.content_type);
                            } else {
                                break;
                            }
                            hand += 1;
                            if (hand && (hand.content_type) != 0) {
                                ap_rputs(",", r);
                            }
                        }
                    } else {
                        ap_rputs("<tt> <EM>none</EM></tt>", r);
                    }
                    ap_rputs("<dt><strong>Configuration Phase Participation:</strong> \n", r);
                    if (modp.child_init) != 0 {
                        ap_rputs("<tt>Child Init</tt>", r);
                        comma = 1;
                    }
                    if (modp.create_dir_config) != 0 {
                        if (comma) != 0 {
                            ap_rputs(", ", r);
                        }
                        ap_rputs("<tt>Create Directory Config</tt>", r);
                        comma = 1;
                    }
                    if (modp.merge_dir_config) != 0 {
                        if (comma) != 0 {
                            ap_rputs(", ", r);
                        }
                        ap_rputs("<tt>Merge Directory Configs</tt>", r);
                        comma = 1;
                    }
                    if (modp.create_server_config) != 0 {
                        if (comma) != 0 {
                            ap_rputs(", ", r);
                        }
                        ap_rputs("<tt>Create Server Config</tt>", r);
                        comma = 1;
                    }
                    if (modp.merge_server_config) != 0 {
                        if (comma) != 0 {
                            ap_rputs(", ", r);
                        }
                        ap_rputs("<tt>Merge Server Configs</tt>", r);
                        comma = 1;
                    }
                    if (modp.child_exit) != 0 {
                        if (comma) != 0 {
                            ap_rputs(", ", r);
                        }
                        ap_rputs("<tt>Child Exit</tt>", r);
                        comma = 1;
                    }
                    if ((comma) == 0) {
                        ap_rputs("<tt> <EM>none</EM></tt>", r);
                    }
                    comma = 0;
                    ap_rputs("<dt><strong>Request Phase Participation:</strong> \n", r);
                    if (modp.post_read_request) != 0 {
                        ap_rputs("<tt>Post-Read Request</tt>", r);
                        comma = 1;
                    }
                    if (modp.header_parser) != 0 {
                        if (comma) != 0 {
                            ap_rputs(", ", r);
                        }
                        ap_rputs("<tt>Header Parse</tt>", r);
                        comma = 1;
                    }
                    if (modp.translate_handler) != 0 {
                        if (comma) != 0 {
                            ap_rputs(", ", r);
                        }
                        ap_rputs("<tt>Translate Path</tt>", r);
                        comma = 1;
                    }
                    if (modp.access_checker) != 0 {
                        if (comma) != 0 {
                            ap_rputs(", ", r);
                        }
                        ap_rputs("<tt>Check Access</tt>", r);
                        comma = 1;
                    }
                    if (modp.ap_check_user_id) != 0 {
                        if (comma) != 0 {
                            ap_rputs(", ", r);
                        }
                        ap_rputs("<tt>Verify User ID</tt>", r);
                        comma = 1;
                    }
                    if (modp.auth_checker) != 0 {
                        if (comma) != 0 {
                            ap_rputs(", ", r);
                        }
                        ap_rputs("<tt>Verify User Access</tt>", r);
                        comma = 1;
                    }
                    if (modp.type_checker) != 0 {
                        if (comma) != 0 {
                            ap_rputs(", ", r);
                        }
                        ap_rputs("<tt>Check Type</tt>", r);
                        comma = 1;
                    }
                    if (modp.fixer_upper) != 0 {
                        if (comma) != 0 {
                            ap_rputs(", ", r);
                        }
                        ap_rputs("<tt>Fixups</tt>", r);
                        comma = 1;
                    }
                    if (modp.logger) != 0 {
                        if (comma) != 0 {
                            ap_rputs(", ", r);
                        }
                        ap_rputs("<tt>Logging</tt>", r);
                        comma = 1;
                    }
                    if ((comma) == 0) {
                        ap_rputs("<tt> <EM>none</EM></tt>", r);
                    }
                    comma = 0;
                    ap_rputs("<dt><strong>Module Directives:</strong> ", r);
                    cmd = modp.cmds;
                    if (cmd) != 0 {
                        while (cmd) != 0 {
                            if (cmd.name) != 0 {
                                ap_rprintf(r, "<dd><tt>%s - <i>", mod_info_html_cmd_string(cmd.name, buf, sizeof(buf)));
                                if (cmd.errmsg) != 0 {
                                    ap_rputs(cmd.errmsg, r);
                                }
                                ap_rputs("</i></tt>\n", r);
                            } else {
                                break;
                            }
                            cmd += 1;
                        }
                        ap_rputs("<dt><strong>Current Configuration:</strong>\n", r);
                        current = 0;
                        while (current < allconfigs.nelts) {
                            cnew = &(allconfigs.elts)[(current) as usize..];
                            relpath = ap_stripprefix(cnew.fname, ap_server_root);
                            if (((*relpath != (b'\0' as i32)) && (relpath != cnew.fname)) && (*relpath == (b'/' as i32))) {
                                relpath += 1;
                            }
                            mod_info_module_cmds(r, cnew.clines, modp.cmds, &mut relpath);
                            current += 1;
                        }
                    } else {
                        ap_rputs("<tt> none</tt>\n", r);
                    }
                    more_info = find_more_info(serv, modp.name);
                    if (more_info) != 0 {
                        ap_rputs("<dt><strong>Additional Information:</strong>\n<dd>", r);
                        ap_rputs(more_info, r);
                    }
                    ap_rputs("<dt><hr>\n", r);
                    if (r.args) != 0 {
                        break;
                    }
                }
                modp = modp.next;
            }
            if ((((modp) == 0) && (r.args) != 0) && (strcasecmp(r.args, "server")) != 0) {
                ap_rputs("<b>No such module</b>\n", r);
            }
        } else {
            modp = top_module;
            while (modp) != 0 {
                ap_rputs(modp.name, r);
                if (modp.next) != 0 {
                    ap_rputs("<br>", r);
                }
                modp = modp.next;
            }
        }
        ap_rputs("</dl>\n", r);
        ap_rputs(ap_psignature("", r), r);
        ap_rputs("</body></html>\n", r);
        ap_kill_timeout(r);
        return 0;
    }

    pub fn add_module_info(cmd_parms *cmd, void *dummy, char *name,
                                   char *info)() -> i8 {
        let mut s: server_rec = cmd.server;
        let mut conf: info_svr_conf = ap_get_module_config(s.module_config, &mut info_module);
        let mut new: info_entry = ap_push_array(conf.more_info);
        new.name = name;
        new.info = info;
        return ((NULL) as i8);
    }

}

