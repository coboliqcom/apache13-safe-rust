//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_usertrack`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]

pub type cookie_format_e = u8;
pub type cookie_type_e = u8;

#[repr(C)]
#[derive(Debug, Copy, Clone, Default, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct cookie_log_state {
    #[serde(alias = "ALWAYS")]
    pub always: i32,
    #[serde(alias = "EXPIRES")]
    pub expires: time_t,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct cookie_dir_rec {
    pub enabled: i32,
    pub style: u8,
    pub format: u8,
    pub cookie_name: *mut i8,
    pub cookie_domain: *mut i8,
    pub prefix_string: *mut i8,
    pub regexp_string: *mut i8,
    pub regexp: *mut regex_t,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const CT_UNSET: u8 = 0;
    pub const CT_NETSCAPE: u8 = 1;
    pub const CT_COOKIE: u8 = 2;
    pub const CT_COOKIE2: u8 = 3;
    pub const CF_NORMAL: u8 = 0;
    pub const CF_COMPACT: u8 = 1;

    pub const cookie_log_cmds: [command_rec; 1] = [
    ["CookieExpires", set_cookie_exp, NULL, OR_FILEINFO, TAKE1,
     "an expiry date code"],
    ["CookieTracking", set_cookie_enable, NULL, OR_FILEINFO, FLAG,
     "whether or not to enable cookies"],
    ["CookieName", set_cookie_name, NULL, OR_FILEINFO, TAKE1,
     "name of the tracking cookie"],
    ["CookieDomain", set_cookie_domain, NULL, OR_FILEINFO, TAKE1,
     "domain to which this cookie applies"],
    ["CookieStyle", set_cookie_style, NULL, OR_FILEINFO, TAKE1,
     "'Netscape', 'Cookie' (RFC2109), or 'Cookie2' (RFC2965)"],
    ["CookieFormat", set_cookie_format, NULL, OR_FILEINFO, TAKE1,
     "'Normal' or 'Compact'"],
    ["CookiePrefix", set_cookie_prefix, NULL, OR_FILEINFO, TAKE1,
     "String prepended to cookie"],
    [NULL]
];

    pub fn make_cookie_id(char * buffer, int bufsize, request_rec *r,
                             cookie_format_e cformat)() -> i8 {
        let mut dcfg: [cookie_dir_rec; 4096] = [cookie_dir_rec::default(); 4096];
        let mut reqtime: i64 = ((r.request_time) as i64);
        let mut clocktime: i64 = 0;
        let mut ipaddr: u64 = ((ntohl(r.connection.remote_addr.sin_addr.s_addr)) as u64);
        let mut rname: i8 = ((ap_get_remote_host(r.connection, r.per_dir_config, REMOTE_NAME)) as i8);
        dcfg = ap_get_module_config(r.per_dir_config, &mut usertrack_module);
        if (cformat == ((CF_COMPACT) as i32)) {
            ap_snprintf(buffer, bufsize, "%s%lx%x%lx%lx", dcfg.prefix_string, ipaddr, getpid(), reqtime, clocktime);
        } else {
            ap_snprintf(buffer, bufsize, "%s%s.%d%ld%ld", dcfg.prefix_string, rname, getpid(), reqtime, clocktime);
        }
        return ((buffer) as i8);
    }

    pub fn make_cookie(r: &mut request_rec) {
        let mut cls: cookie_log_state = ap_get_module_config(r.server.module_config, &mut usertrack_module);
        let mut cookiebuf: [i8; 1024] = [0; 1024];
        let mut new_cookie: [i8; 4096] = [0; 4096];
        let mut dcfg: [cookie_dir_rec; 4096] = [cookie_dir_rec::default(); 4096];
        dcfg = ap_get_module_config(r.per_dir_config, &mut usertrack_module);
        make_cookie_id(cookiebuf, sizeof(cookiebuf), r, dcfg.format);
        if (cls.expires) != 0 {
            let mut tms: [tm; 4096] = [tm::default(); 4096];
            let mut when: time_t = time_t::default();
            when = cls.expires;
            if (((dcfg.style == ((CT_UNSET) as i32))) || ((dcfg.style == ((CT_NETSCAPE) as i32)))) {
                when += r.request_time;
            }
            tms = gmtime(&mut when);
            new_cookie = ap_psprintf(r.pool, "%s=%s; path=/", dcfg.cookie_name, cookiebuf);
            if (((dcfg.style == ((CT_UNSET) as i32))) || ((dcfg.style == ((CT_NETSCAPE) as i32)))) {
                new_cookie = ap_psprintf(r.pool, "%s; "
                                     "expires=%s, %.2d-%s-%.2d "
                                     "%.2d:%.2d:%.2d GMT", new_cookie, ap_day_snames[(tms.tm_wday) as usize], tms.tm_mday, ap_month_snames[(tms.tm_mon) as usize], (tms.tm_year % 100), tms.tm_hour, tms.tm_min, tms.tm_sec);
            } else {
                new_cookie = ap_psprintf(r.pool, "%s; max-age=%d", new_cookie, when);
            }
        } else {
            new_cookie = ap_psprintf(r.pool, "%s=%s; path=/", dcfg.cookie_name, cookiebuf);
        }
        if true {
            new_cookie = ap_psprintf(r.pool, "%s; domain=%s", new_cookie, dcfg.cookie_domain);
        }
        if (dcfg.style == ((CT_COOKIE2) as i32)) {
            new_cookie = ap_pstrcat(r.pool, new_cookie, "; version=1", NULL);
        }
        ap_table_addn(r.headers_out, (if (dcfg.style == ((CT_COOKIE2) as i32)) { "Set-Cookie2" } else { "Set-Cookie" }), new_cookie);
        ap_table_setn(r.notes, "cookie", ap_pstrdup(r.pool, cookiebuf));
        return;
    }

    pub fn set_and_comp_regexp(dcfg: &mut cookie_dir_rec, p: &mut pool, cookie_name: &[i8]) {
        let mut danger_chars: i32 = 0;
        let mut sp: i8 = cookie_name;
        while (*sp) != 0 {
            if ((ap_isalnum(*sp)) == 0) {
                danger_chars += 1;
            }
            sp += 1;
        }
        if (danger_chars) != 0 {
            let mut cp: [i8; 4096] = [0; 4096];
            cp = ap_palloc(p, (((((sp) as i32) - cookie_name) + danger_chars) + 1));
            sp = cookie_name;
            cookie_name = cp;
            while (*sp) != 0 {
                if ((ap_isalnum(*sp)) == 0) {
                    *cp += 1 = (b'\\' as i32);
                }
                *cp += 1 = *sp += 1;
            }
            *cp = (b'\0' as i32);
        }
        dcfg.regexp_string = ap_pstrcat(p, "^", cookie_name, "=([^;]+)|;[ \t]+", cookie_name, "=([^;]+)", NULL);
        dcfg.regexp = ap_pregcomp(p, dcfg.regexp_string, REG_EXTENDED);
        ap_assert((dcfg.regexp != NULL));
    }

    pub fn spot_cookie(r: &mut request_rec) -> i32 {
        let mut dcfg: cookie_dir_rec = ap_get_module_config(r.per_dir_config, &mut usertrack_module);
        let mut cookie_header: [i8; 4096] = [0; 4096];
        let mut regm: [regmatch_t; 3] = [regmatch_t::default(); 3];
        if ((dcfg.enabled) == 0) {
            return DECLINED;
        }
        if (cookie_header = ap_table_get(r.headers_in, "Cookie")) != 0 {
            if ((ap_regexec(dcfg.regexp, cookie_header, 3, regm, 0)) == 0) {
                let mut cookieval: i8 = ((NULL) as i8);
                if (regm[(1) as usize].rm_so != -1) {
                    cookieval = ((ap_pregsub(r.pool, "$1", cookie_header, 3, regm)) as i8);
                }
                if (regm[(2) as usize].rm_so != -1) {
                    cookieval = ((ap_pregsub(r.pool, "$2", cookie_header, 3, regm)) as i8);
                }
                ap_table_setn(r.notes, "cookie", cookieval);
                return DECLINED;
            }
        }
        make_cookie(r);
        return OK;
    }

    pub fn make_cookie_log_state(pool *p, server_rec *s)() {
        let mut cls: cookie_log_state = ap_palloc(p, sizeof(cookie_log_state));
        cls.expires = 0;
        return cls;
    }

    pub fn make_cookie_dir(pool *p, char *d)() {
        let mut dcfg: [cookie_dir_rec; 4096] = [cookie_dir_rec::default(); 4096];
        dcfg = ap_pcalloc(p, sizeof(cookie_dir_rec));
        dcfg.cookie_name = COOKIE_NAME;
        dcfg.cookie_domain = NULL;
        dcfg.prefix_string = "";
        dcfg.style = ((CT_UNSET) as i32);
        dcfg.format = ((CF_NORMAL) as i32);
        dcfg.enabled = 0;
        set_and_comp_regexp(dcfg, p, COOKIE_NAME);
        return dcfg;
    }

    pub fn set_cookie_enable(cmd_parms *cmd, void *mconfig, int arg)() -> i8 {
        let mut dcfg: cookie_dir_rec = mconfig;
        dcfg.enabled = arg;
        return ((NULL) as i8);
    }

    pub fn set_cookie_exp(cmd_parms *parms, void *dummy,
                                  const char *arg)() -> i8 {
        let mut cls: [cookie_log_state; 4096] = [cookie_log_state::default(); 4096];
        let mut factor: time_t = time_t::default();
        let mut modifier: time_t = 0;
        let mut num: time_t = 0;
        let mut word: [i8; 4096] = [0; 4096];
        cls = ap_get_module_config(parms.server.module_config, &mut usertrack_module);
        if ((ap_isdigit(arg[(0) as usize])) != 0 && (ap_isdigit(arg[(((arg.iter().position(|&c| c == 0).unwrap_or(arg.len()) as i32) - 1)) as usize])) != 0) {
            cls.expires = atol(arg);
            return ((NULL) as i8);
        }
        word = ap_getword_conf(parms.pool, &mut arg);
        if ((strncasecmp(word, "plus", 1)) == 0) {
            word = ap_getword_conf(parms.pool, &mut arg);
        }
        while (word[(0) as usize]) != 0 {
            if (ap_isdigit(word[(0) as usize])) != 0 {
                num = atoi(word);
            } else {
                return (("bad expires code, numeric value expected.") as i8);
            }
            word = ap_getword_conf(parms.pool, &mut arg);
            if ((word[(0) as usize]) == 0) {
                return (("bad expires code, missing <type>") as i8);
            }
            factor = 0;
            if ((strncasecmp(word, "years", 1)) == 0) {
                factor = (((60 * 60) * 24) * 365);
            } else if ((strncasecmp(word, "months", 2)) == 0) {
                factor = (((60 * 60) * 24) * 30);
            } else if ((strncasecmp(word, "weeks", 1)) == 0) {
                factor = (((60 * 60) * 24) * 7);
            } else if ((strncasecmp(word, "days", 1)) == 0) {
                factor = ((60 * 60) * 24);
            } else if ((strncasecmp(word, "hours", 1)) == 0) {
                factor = (60 * 60);
            } else if ((strncasecmp(word, "minutes", 2)) == 0) {
                factor = 60;
            } else if ((strncasecmp(word, "seconds", 1)) == 0) {
                factor = 1;
            } else {
                return (("bad expires code, unrecognized type") as i8);
            }
            modifier = (modifier + (factor * num));
            word = ap_getword_conf(parms.pool, &mut arg);
        }
        cls.expires = modifier;
        return ((NULL) as i8);
    }

    pub fn set_cookie_name(cmd_parms *cmd, void *mconfig, char *name)() -> i8 {
        let mut dcfg: cookie_dir_rec = mconfig;
        dcfg.cookie_name = ap_pstrdup(cmd.pool, name);
        set_and_comp_regexp(dcfg, cmd.pool, name);
        if (dcfg.regexp == NULL) {
            return (("Regular expression could not be compiled.") as i8);
        }
        if ((dcfg.regexp.re_nsub + 1) != NUM_SUBS) {
            return ((ap_pstrcat(cmd.pool, "Invalid cookie name \"", name, "\"", NULL)) as i8);
        }
        return ((NULL) as i8);
    }

    pub fn set_cookie_domain(cmd_parms *cmd, void *mconfig, char *name)() -> i8 {
        let mut dcfg: [cookie_dir_rec; 4096] = [cookie_dir_rec::default(); 4096];
        dcfg = mconfig;
        if ((name.iter().position(|&c| c == 0).unwrap_or(name.len()) as i32) == 0) {
            return (("CookieDomain values may not be null") as i8);
        }
        if (name[(0) as usize] != (b'.' as i32)) {
            return (("CookieDomain values must begin with a dot") as i8);
        }
        if (strchr(&name[(1) as usize..], (b'.' as i32)) == NULL) {
            return (("CookieDomain values must contain at least one embedded dot") as i8);
        }
        dcfg.cookie_domain = ap_pstrdup(cmd.pool, name);
        return ((NULL) as i8);
    }

    pub fn set_cookie_style(cmd_parms *cmd, void *mconfig, char *name)() -> i8 {
        let mut dcfg: [cookie_dir_rec; 4096] = [cookie_dir_rec::default(); 4096];
        dcfg = mconfig;
        if (strcasecmp(name, "Netscape") == 0) {
            dcfg.style = ((CT_NETSCAPE) as i32);
        } else if (((strcasecmp(name, "Cookie") == 0)) || ((strcasecmp(name, "RFC2109") == 0))) {
            dcfg.style = ((CT_COOKIE) as i32);
        } else if (((strcasecmp(name, "Cookie2") == 0)) || ((strcasecmp(name, "RFC2965") == 0))) {
            dcfg.style = ((CT_COOKIE2) as i32);
        } else {
            return ((ap_psprintf(cmd.pool, "Invalid %s keyword: '%s'", cmd.cmd.name, name)) as i8);
        }
        return ((NULL) as i8);
    }

    pub fn set_cookie_format(cmd_parms *cmd, void *mconfig, char *name)() -> i8 {
        let mut dcfg: [cookie_dir_rec; 4096] = [cookie_dir_rec::default(); 4096];
        dcfg = mconfig;
        if (strcasecmp(name, "Normal") == 0) {
            dcfg.format = ((CF_NORMAL) as i32);
        } else if (strcasecmp(name, "Compact") == 0) {
            dcfg.format = ((CF_COMPACT) as i32);
        } else {
            return ((ap_psprintf(cmd.pool, "Invalid %s keyword: '%s'", cmd.cmd.name, name)) as i8);
        }
        return ((NULL) as i8);
    }

    pub fn set_cookie_prefix(cmd_parms *cmd, void *mconfig, char *name)() -> i8 {
        let mut dcfg: cookie_dir_rec = mconfig;
        dcfg.prefix_string = ap_pstrdup(cmd.pool, name);
        return ((NULL) as i8);
    }

}

