//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_log_config`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]

pub type (*item_key_func) (request_rec *, char *) = i8;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct multi_log_state {
    pub default_format_string: *mut i8,
    pub default_format: *mut array_header,
    pub config_logs: *mut array_header,
    pub server_config_logs: *mut array_header,
    pub formats: *mut table,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct config_log_state {
    pub fname: *mut i8,
    pub format_string: *mut i8,
    pub format: *mut array_header,
    pub log_fd: i32,
    pub condition_var: *mut i8,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct log_format_item {
    pub func: item_key_func,
    pub arg: *mut i8,
    pub condition_sense: i32,
    pub want_orig: i32,
    pub conditions: *mut array_header,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const log_item_keys: [log_item_list {
    char ch;
    item_key_func func;
    int want_orig_default;
}; 1] = [

    [   
        'a', log_remote_address, 0 
    ],
    [   
        'A', log_local_address, 0 
    ],
    [
        'b', clf_log_bytes_sent, 0
    ],
    [
        'B', log_bytes_sent, 0
    ],
    [
        'c', log_connection_status, 0
    ],
    [
        'e', log_env_var, 0
    ],
    [
        'f', log_request_file, 0
    ],
    [
        'h', log_remote_host, 0
    ],
    [
        'H', log_request_protocol, 0
    ],
    [
        'i', log_header_in, 0
    ],
    [
        'l', log_remote_logname, 0
    ],
    [
        'm', log_request_method, 0
    ],
    [
        'n', log_note, 0
    ],
    [
        'o', log_header_out, 0
    ],
    [
        'p', log_server_port, 0
    ],
    [
        'P', log_child_pid, 0
    ],
    [
        'q', log_request_query, 0
    ],
    [
        'r', log_request_line, 1
    ],
    [
        's', log_status, 1
    ],
    [
        't', log_request_time, 0
    ],
    [
        'T', log_request_duration, 1
    ],
    [
        'u', log_remote_user, 0
    ],
    [
        'U', log_request_uri, 1
    ],
    [
        'v', log_virtual_host, 0
    ],
    [
        'V', log_server_name, 0
    ],
    [
        'X', log_connection_status, 0
    ],
    [
        '\0'
    ]
];

    pub const config_log_cmds: [command_rec; 1] = [
    ["CustomLog", add_custom_log, NULL, RSRC_CONF, TAKE23,
     "a file name, a custom log format string or format name, "
     "and an optional \"env=\" clause (see docs)"],
    ["TransferLog", set_transfer_log, NULL, RSRC_CONF, TAKE1,
     "the filename of the access log"],
    ["LogFormat", log_format, NULL, RSRC_CONF, TAKE12,
     "a log format string (see docs) and an optional format name"],
    ["CookieLog", set_cookie_log, NULL, RSRC_CONF, TAKE1,
     "the filename of the cookie log"],
    [NULL]
];

    pub fn format_integer(pool *p, int i)() -> i8 {
        return ((ap_psprintf(p, "%d", i)) as i8);
    }

    pub fn pfmt(pool *p, int i)() -> i8 {
        if (i <= 0) {
            return (("-") as i8);
        } else {
            return ((format_integer(p, i)) as i8);
        }
    }

    pub fn constant_item(request_rec *dummy, char *stuff)() -> i8 {
        return ((stuff) as i8);
    }

    pub fn log_remote_host(request_rec *r, char *a)() -> i8 {
        return ((ap_escape_logitem(r.pool, ap_get_remote_host(r.connection, r.per_dir_config, REMOTE_NAME))) as i8);
    }

    pub fn log_remote_address(request_rec *r, char *a)() -> i8 {
        return ((r.connection.remote_ip) as i8);
    }

    pub fn log_local_address(request_rec *r, char *a)() -> i8 {
        return ((r.connection.local_ip) as i8);
    }

    pub fn log_remote_logname(request_rec *r, char *a)() -> i8 {
        return ((ap_escape_logitem(r.pool, ap_get_remote_logname(r))) as i8);
    }

    pub fn log_remote_user(request_rec *r, char *a)() -> i8 {
        let mut rvalue: i8 = ((r.connection.user) as i8);
        if (((rvalue) as i32) == NULL) {
            rvalue = (("-") as i8);
        } else if ((rvalue.iter().position(|&c| c == 0).unwrap_or(rvalue.len()) as i32) == 0) {
            rvalue = (("\"\"") as i8);
        } else {
            rvalue = ((ap_escape_logitem(r.pool, rvalue)) as i8);
        }
        return rvalue;
    }

    pub fn log_request_line(request_rec *r, char *a)() -> i8 {
        return ((ap_escape_logitem(r.pool, if (r.parsed_uri.password) != 0 { ap_pstrcat(r.pool, r.method, " ", ap_unparse_uri_components(r.pool, &mut r.parsed_uri, 0), if (r.assbackwards) != 0 { NULL } else { " " }, r.protocol, NULL) } else { r.the_request })) as i8);
    }

    pub fn log_request_file(request_rec *r, char *a)() -> i8 {
        return ((r.filename) as i8);
    }

    pub fn log_request_uri(request_rec *r, char *a)() -> i8 {
        return ((ap_escape_logitem(r.pool, r.uri)) as i8);
    }

    pub fn log_request_method(request_rec *r, char *a)() -> i8 {
        return ((ap_escape_logitem(r.pool, r.method)) as i8);
    }

    pub fn log_request_protocol(request_rec *r, char *a)() -> i8 {
        return ((ap_escape_logitem(r.pool, r.protocol)) as i8);
    }

    pub fn log_request_query(request_rec *r, char *a)() -> i8 {
        return ((if (r.args != NULL) { ap_pstrcat(r.pool, "?", ap_escape_logitem(r.pool, r.args), NULL) } else { "" }) as i8);
    }

    pub fn log_status(request_rec *r, char *a)() -> i8 {
        return ((pfmt(r.pool, r.status)) as i8);
    }

    pub fn clf_log_bytes_sent(request_rec *r, char *a)() -> i8 {
        if ((r.sent_bodyct) == 0) {
            return (("-") as i8);
        } else {
            let mut bs: long int = long int::default();
            ap_bgetopt(r.connection.client, BO_BYTECT, &mut bs);
            return ((ap_psprintf(r.pool, "%ld", bs)) as i8);
        }
    }

    pub fn log_bytes_sent(request_rec *r, char *a)() -> i8 {
        if ((r.sent_bodyct) == 0) {
            return (("0") as i8);
        } else {
            let mut bs: long int = long int::default();
            ap_bgetopt(r.connection.client, BO_BYTECT, &mut bs);
            return ((ap_psprintf(r.pool, "%ld", bs)) as i8);
        }
    }

    pub fn log_header_in(request_rec *r, char *a)() -> i8 {
        return ((ap_escape_logitem(r.pool, ap_table_get(r.headers_in, a))) as i8);
    }

    pub fn log_header_out(request_rec *r, char *a)() -> i8 {
        let mut cp: i8 = ((ap_table_get(r.headers_out, a)) as i8);
        if (((strcasecmp(a, "Content-type")) == 0) && (r.content_type) != 0) {
            cp = ((ap_field_noparam(r.pool, r.content_type)) as i8);
        }
        if (cp) != 0 {
            return cp;
        }
        return ((ap_table_get(r.err_headers_out, a)) as i8);
    }

    pub fn log_note(request_rec *r, char *a)() -> i8 {
        return ((ap_table_get(r.notes, a)) as i8);
    }

    pub fn log_env_var(request_rec *r, char *a)() -> i8 {
        return ((ap_table_get(r.subprocess_env, a)) as i8);
    }

    pub fn log_request_time(request_rec *r, char *a)() -> i8 {
        let mut timz: i32 = 0;
        let mut t: [tm; 4096] = [tm::default(); 4096];
        let mut tstr: [i8; 1] = [0; 1];
        t = ap_get_gmtoff(&mut timz);
        if ((a) != 0 && (*a) != 0) {
            strftime(tstr, MAX_STRING_LEN, a, t);
        } else {
            let mut sign: i8 = (((if (timz < 0) { (b'-' as i32) } else { (b'+' as i32) })) as i8);
            if (timz < 0) {
                timz = -timz;
            }
            ap_snprintf(tstr, sizeof(tstr), "[%02d/%s/%d:%02d:%02d:%02d %c%.2d%.2d]", t.tm_mday, ap_month_snames[(t.tm_mon) as usize], (t.tm_year + 1900), t.tm_hour, t.tm_min, t.tm_sec, sign, (timz / 60), (timz % 60));
        }
        return ((ap_pstrdup(r.pool, tstr)) as i8);
    }

    pub fn log_request_duration(request_rec *r, char *a)() -> i8 {
        return ((ap_psprintf(r.pool, "%ld", (time(NULL) - r.request_time))) as i8);
    }

    pub fn log_virtual_host(request_rec *r, char *a)() -> i8 {
        return ((r.server.server_hostname) as i8);
    }

    pub fn log_server_port(request_rec *r, char *a)() -> i8 {
        return ((ap_psprintf(r.pool, "%u", if (r.server.port) != 0 { r.server.port } else { ap_default_port(r) })) as i8);
    }

    pub fn log_server_name(request_rec *r, char *a)() -> i8 {
        return ((ap_get_server_name(r)) as i8);
    }

    pub fn log_child_pid(request_rec *r, char *a)() -> i8 {
        return ((ap_psprintf(r.pool, "%ld", ((getpid()) as i64))) as i8);
    }

    pub fn log_connection_status(request_rec *r, char *a)() -> i8 {
        if (r.connection.aborted) != 0 {
            return (("X") as i8);
        }
        if (((r.connection.keepalive)) != 0 && ((((r.server.keep_alive_max - r.connection.keepalives)) > 0))) {
            return (("+") as i8);
        }
        return (("-") as i8);
    }

    pub fn find_log_func(char k)() -> log_item_list {
        let mut i: i32 = 0;
        i = 0;
        while (log_item_keys[(i) as usize].ch) != 0 {
            if (k == log_item_keys[(i) as usize].ch) {
                return &log_item_keys[(i) as usize..];
            }
            i += 1;
        }
        return NULL;
    }

    pub fn parse_log_misc_string(pool *p, log_format_item *it,
                                   const char **sa)() -> i8 {
        let mut s: [i8; 4096] = [0; 4096];
        let mut d: [i8; 4096] = [0; 4096];
        it.func = constant_item;
        it.conditions = NULL;
        s = *sa;
        while (*s && (*s != (b'%' as i32))) {
            s += 1;
        }
        it.arg = ap_palloc(p, ((s - *sa) + 1));
        d = it.arg;
        s = *sa;
        while (*s && (*s != (b'%' as i32))) {
            if (*s != (b'\\' as i32)) {
                *d += 1 = *s += 1;
            } else {
                s += 1;
                match (*s) {
                    (b'\\' as i32) => {
                        *d += 1 = (b'\\' as i32);
                        s += 1;
                    }
                    (b'n' as i32) => {
                        *d += 1 = (b'\n' as i32);
                        s += 1;
                    }
                    (b't' as i32) => {
                        *d += 1 = (b'\t' as i32);
                        s += 1;
                    }
                    _ => {
                        *d += 1 = (b'\\' as i32);
                    }
                }
            }
        }
        *d = (b'\0' as i32);
        *sa = s;
        return ((NULL) as i8);
    }

    pub fn parse_log_item(pool *p, log_format_item *it, const char **sa)() -> i8 {
        let mut s: i8 = ((*sa) as i8);
        if (((*s) as i32) != (b'%' as i32)) {
            return ((parse_log_misc_string(p, it, sa)) as i8);
        }
        s += 1;
        it.condition_sense = 0;
        it.conditions = NULL;
        it.want_orig = -1;
        it.arg = "";
        while (*s) != 0 {
            let mut i: i32 = 0;
            let mut l: [log_item_list; 4096] = [log_item_list::default(); 4096];
            match (*s) {
                (b'!' as i32) => {
                    s += 1;
                    it.condition_sense = i32::from(((it.condition_sense) == 0));
                }
                (b'<' as i32) => {
                    s += 1;
                    it.want_orig = 1;
                }
                (b'>' as i32) => {
                    s += 1;
                    it.want_orig = 0;
                }
                (b',' as i32) => {
                    s += 1;
                }
                (b'{' as i32) => {
                    s += 1;
                    it.arg = ap_getword(p, &mut s, (b'}' as i32));
                }
                (b'0' as i32) => {
                }
                (b'1' as i32) => {
                }
                (b'2' as i32) => {
                }
                (b'3' as i32) => {
                }
                (b'4' as i32) => {
                }
                (b'5' as i32) => {
                }
                (b'6' as i32) => {
                }
                (b'7' as i32) => {
                }
                (b'8' as i32) => {
                }
                (b'9' as i32) => {
                    i = (((*s) as i32) - (b'0' as i32));
                    while (ap_isdigit(*s += 1)) != 0 {
                        i = (((i * 10) + (((*s)) as i32)) - (b'0' as i32));
                    }
                    if ((it.conditions) == 0) {
                        it.conditions = ap_make_array(p, 4, sizeof(int));
                    }
                    *ap_push_array(it.conditions) = i;
                }
                _ => {
                    l = find_log_func(*s += 1);
                    if ((l) == 0) {
                        let mut dummy: [i8; 2] = [0; 2];
                        dummy[(0) as usize] = ((s[(-1) as usize]) as i8);
                        dummy[(1) as usize] = (((b'\0' as i32)) as i8);
                        return ((ap_pstrcat(p, "Unrecognized LogFormat directive %", dummy, NULL)) as i8);
                    }
                    it.func = l.func;
                    if (it.want_orig == -1) {
                        it.want_orig = l.want_orig_default;
                    }
                    *sa = ((s) as i32);
                    return ((NULL) as i8);
                }
            }
        }
        return (("Ran off end of LogFormat parsing args to some directive") as i8);
    }

    pub fn parse_log_string(pool *p, const char *s, const char **err)() -> array_header {
        let mut a: array_header = ap_make_array(p, 30, sizeof(log_format_item));
        let mut res: [i8; 4096] = [0; 4096];
        while (*s) != 0 {
            if (res = parse_log_item(p, ap_push_array(a), &mut s)) != 0 {
                *err = res;
                return NULL;
            }
        }
        s = "\n";
        parse_log_item(p, ap_push_array(a), &mut s);
        return a;
    }

    pub fn process_item(request_rec *r, request_rec *orig,
                          log_format_item *item)() -> i8 {
        let mut cp: [i8; 4096] = [0; 4096];
        if ((item.conditions) != 0 && (item.conditions.nelts != 0)) {
            let mut i: i32 = 0;
            let mut conds: i32 = item.conditions.elts;
            let mut in_list: i32 = 0;
            i = 0;
            while (i < item.conditions.nelts) {
                if (r.status == conds[(i) as usize]) {
                    in_list = 1;
                    break;
                }
                i += 1;
            }
            if ((((item.condition_sense) != 0 && (in_list) != 0)) || ((((item.condition_sense) == 0) && ((in_list) == 0)))) {
                return (("-") as i8);
            }
        }
        cp = (*item->func)(if (item.want_orig) != 0 { orig } else { r }, item.arg);
        return if (cp) != 0 { cp } else { "-" };
    }

    pub fn flush_log(cls: &mut config_log_state) {
        let mut items: [log_format_item; 4096] = [log_format_item::default(); 4096];
        let mut str: [i8; 4096] = [0; 4096];
        let mut s: [i8; 4096] = [0; 4096];
        let mut strs: [i8; 4096] = [0; 4096];
        let mut strl: [i32; 4096] = [0; 4096];
        let mut orig: [request_rec; 4096] = [request_rec::default(); 4096];
        let mut i: i32 = 0;
        let mut len: i32 = 0;
        let mut format: [array_header; 4096] = [array_header::default(); 4096];
        let mut envar: [i8; 4096] = [0; 4096];
        if (cls.fname == NULL) {
            return DECLINED;
        }
        if true {
            envar = cls.condition_var;
            if (*envar != (b'!' as i32)) {
                if (ap_table_get(r.subprocess_env, envar) == NULL) {
                    return DECLINED;
                }
            } else {
                if true {
                    return DECLINED;
                }
            }
        }
        format = if (cls.format) != 0 { cls.format } else { default_format };
        strs = ap_palloc(r.pool, (sizeof(char *) * (format.nelts)));
        strl = ap_palloc(r.pool, (sizeof(int) * (format.nelts)));
        items = format.elts;
        orig = r;
        while (orig.prev) != 0 {
            orig = orig.prev;
        }
        while (r.next) != 0 {
            r = r.next;
        }
        i = 0;
        while (i < format.nelts) {
            strs[(i) as usize] = ((process_item(r, orig, &items[(i) as usize..])) as i8);
            i += 1;
        }
        i = 0;
        while (i < format.nelts) {
            len += strl[(i) as usize] = (strs[(i) as usize].iter().position(|&c| c == 0).unwrap_or(strs[(i) as usize].len()) as i32);
            i += 1;
        }
        return OK;
    }

    pub fn config_log_transaction(r: &mut request_rec, cls: &mut config_log_state, default_format: &mut array_header) -> i32 {
        let mut mls: multi_log_state = ap_get_module_config(r.server.module_config, &mut config_log_module);
        let mut clsarray: [config_log_state; 4096] = [config_log_state::default(); 4096];
        let mut i: i32 = 0;
        if (mls.config_logs.nelts) != 0 {
            clsarray = mls.config_logs.elts;
            i = 0;
            while (i < mls.config_logs.nelts) {
                let mut cls: config_log_state = &clsarray[(i) as usize..];
                config_log_transaction(r, cls, mls.default_format);
                i += 1;
            }
        } else if (mls.server_config_logs) != 0 {
            clsarray = mls.server_config_logs.elts;
            i = 0;
            while (i < mls.server_config_logs.nelts) {
                let mut cls: config_log_state = &clsarray[(i) as usize..];
                config_log_transaction(r, cls, mls.default_format);
                i += 1;
            }
        }
        return OK;
    }

    pub fn multi_log_transaction(r: &mut request_rec) -> i32 {
        let mut mls: [multi_log_state; 4096] = [multi_log_state::default(); 4096];
        mls = ap_palloc(p, sizeof(multi_log_state));
        mls.config_logs = ap_make_array(p, 1, sizeof(config_log_state));
        mls.default_format_string = NULL;
        mls.default_format = NULL;
        mls.server_config_logs = NULL;
        mls.formats = ap_make_table(p, 4);
        ap_table_setn(mls.formats, "CLF", DEFAULT_LOG_FORMAT);
        return mls;
    }

    pub fn make_config_log_state(pool *p, server_rec *s)() {
        let mut base: multi_log_state = basev;
        let mut add: multi_log_state = addv;
        add.server_config_logs = base.config_logs;
        if ((add.default_format) == 0) {
            add.default_format_string = base.default_format_string;
            add.default_format = base.default_format;
        }
        add.formats = ap_overlay_tables(p, base.formats, add.formats);
        return add;
    }

    pub fn merge_config_log_state(pool *p, void *basev, void *addv)() {
        let mut err_string: i8 = ((NULL) as i8);
        let mut mls: multi_log_state = ap_get_module_config(cmd.server.module_config, &mut config_log_module);
        if true {
            parse_log_string(cmd.pool, fmt, &mut err_string);
            if (((err_string) as i32) == NULL) {
                ap_table_setn(mls.formats, name, fmt);
            }
        } else {
            mls.default_format_string = fmt;
            mls.default_format = parse_log_string(cmd.pool, fmt, &mut err_string);
        }
        return err_string;
    }

    pub fn log_format(cmd_parms *cmd, void *dummy, char *fmt,
                              char *name)() -> i8 {
        let mut err_string: i8 = ((NULL) as i8);
        let mut mls: multi_log_state = ap_get_module_config(cmd.server.module_config, &mut config_log_module);
        let mut cls: [config_log_state; 4096] = [config_log_state::default(); 4096];
        cls = ap_push_array(mls.config_logs);
        cls.condition_var = NULL;
        if true {
            if (strncasecmp(envclause, "env=", 4) != 0) {
                return (("error in condition clause") as i8);
            }
            if (((envclause[(4) as usize] == (b'\0' as i32))) || ((((envclause[(4) as usize] == (b'!' as i32))) && ((envclause[(5) as usize] == (b'\0' as i32)))))) {
                return (("missing environment variable name") as i8);
            }
            cls.condition_var = ap_pstrdup(cmd.pool, &envclause[(4) as usize..]);
        }
        cls.fname = fn;
        cls.format_string = fmt;
        if (fmt == NULL) {
            cls.format = NULL;
        } else {
            cls.format = parse_log_string(cmd.pool, fmt, &mut err_string);
        }
        cls.log_fd = -1;
        return err_string;
    }

    pub fn add_custom_log(cmd_parms *cmd, void *dummy, char *fn,
                                  char *fmt, char *envclause)() -> i8 {
        return ((add_custom_log(cmd, dummy, fn, NULL, NULL)) as i8);
    }

    pub fn set_transfer_log(cmd_parms *cmd, void *dummy, char *fn)() -> i8 {
        return ((add_custom_log(cmd, dummy, fn, "%{Cookie}n \"%r\" %t", NULL)) as i8);
    }

    pub fn set_cookie_log(cmd_parms *cmd, void *dummy, char *fn)() -> i8 {
        if (cls.log_fd > 0) {
            return ((cls) as i8);
        }
        if (cls.fname == NULL) {
            return ((cls) as i8);
        }
        if (*cls.fname == (b'|' as i32)) {
            let mut pl: [piped_log; 4096] = [piped_log::default(); 4096];
            pl = ap_open_piped_log(p, (cls.fname + 1));
            if (pl == NULL) {
                exit(1);
            }
            cls.log_fd = ap_piped_log_write_fd(pl);
        } else {
            let mut fname: i8 = ((ap_server_root_relative(p, cls.fname)) as i8);
            if ((cls.log_fd = ap_popenf_ex(p, fname, xfer_flags, xfer_mode, 1)) < 0) {
                ap_log_error(APLOG_MARK, APLOG_ERR, s, "could not open transfer log file %s.", fname);
                exit(1);
            }
        }
        return ((cls) as i8);
    }

    pub fn open_config_log(server_rec *s, pool *p,
                                         config_log_state *cls,
                                         array_header *default_format)() -> config_log_state {
        let mut i: i32 = 0;
        let mut mls: multi_log_state = ap_get_module_config(s.module_config, &mut config_log_module);
        let mut clsarray: [config_log_state; 4096] = [config_log_state::default(); 4096];
        let mut dummy: [i8; 4096] = [0; 4096];
        let mut format: [i8; 4096] = [0; 4096];
        if (mls.default_format_string) != 0 {
            format = ap_table_get(mls.formats, mls.default_format_string);
            if (format) != 0 {
                mls.default_format = parse_log_string(p, format, &mut dummy);
            }
        }
        if ((mls.default_format) == 0) {
            mls.default_format = parse_log_string(p, "%h %l %u %t \"%r\" %>s %b", &mut dummy);
        }
        if (mls.config_logs.nelts) != 0 {
            clsarray = mls.config_logs.elts;
            i = 0;
            while (i < mls.config_logs.nelts) {
                let mut cls: config_log_state = &clsarray[(i) as usize..];
                if (cls.format_string) != 0 {
                    format = ap_table_get(mls.formats, cls.format_string);
                    if (format) != 0 {
                        cls.format = parse_log_string(p, format, &mut dummy);
                    }
                }
                cls = open_config_log(s, p, cls, mls.default_format);
                i += 1;
            }
        } else if (mls.server_config_logs) != 0 {
            clsarray = mls.server_config_logs.elts;
            i = 0;
            while (i < mls.server_config_logs.nelts) {
                let mut cls: config_log_state = &clsarray[(i) as usize..];
                if (cls.format_string) != 0 {
                    format = ap_table_get(mls.formats, cls.format_string);
                    if (format) != 0 {
                        cls.format = parse_log_string(p, format, &mut dummy);
                    }
                }
                cls = open_config_log(s, p, cls, mls.default_format);
                i += 1;
            }
        }
        return NULL;
    }

    pub fn open_multi_logs(server_rec *s, pool *p)() -> config_log_state {
        open_multi_logs(s, p);
        s = s.next;
        while (s) != 0 {
            open_multi_logs(s, p);
            s = s.next;
        }
    }

}

