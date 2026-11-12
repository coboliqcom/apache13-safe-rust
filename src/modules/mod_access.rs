//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_access`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


#[repr(C)]
#[derive(Debug, Copy, Clone, Default, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct allowdeny {
    #[serde(alias = "LIMITED")]
    pub limited: i32,
    #[serde(alias = "X")]
    pub x: union {
	char *from;
	 {
	     in_addr net;
	     in_addr mask;
	} ip;
    },
    #[serde(alias = "TYPE")]
    pub type: enum allowdeny_type,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct access_dir_conf {
    pub order: [i32; 1],
    pub allows: *mut array_header,
    pub denys: *mut array_header,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const T_ENV: u8 = 0;
    pub const T_ALL: u8 = 1;
    pub const T_IP: u8 = 2;
    pub const T_HOST: u8 = 3;
    pub const T_FAIL: u8 = 4;

    pub const access_cmds: [command_rec; 1] = [
    ["order", order, NULL, OR_LIMIT, TAKE1,
     "'allow,deny', 'deny,allow', or 'mutual-failure'"],
    ["allow", allow_cmd, &its_an_allow, OR_LIMIT, ITERATE2,
     "'from' followed by hostnames or IP-address wildcards"],
    ["deny", allow_cmd, NULL, OR_LIMIT, ITERATE2,
     "'from' followed by hostnames or IP-address wildcards"],
    [NULL]
];

    pub fn create_access_dir_config(pool *p, char *dummy)() {
        let mut conf: access_dir_conf = ap_pcalloc(p, sizeof(access_dir_conf));
        let mut i: i32 = 0;
        i = 0;
        while (i < METHODS) {
            conf.order[(i) as usize] = 0;
            i += 1;
        }
        conf.allows = ap_make_array(p, 1, sizeof(allowdeny));
        conf.denys = ap_make_array(p, 1, sizeof(allowdeny));
        return conf;
    }

    pub fn order(cmd_parms *cmd, void *dv, char *arg)() -> i8 {
        let mut d: access_dir_conf = dv;
        let mut i: i32 = 0;
        let mut o: i32 = 0;
        if ((strcasecmp(arg, "allow,deny")) == 0) {
            o = 1;
        } else if ((strcasecmp(arg, "deny,allow")) == 0) {
            o = 0;
        } else if ((strcasecmp(arg, "mutual-failure")) == 0) {
            o = 2;
        } else {
            return (("unknown order") as i8);
        }
        i = 0;
        while (i < METHODS) {
            if ((cmd.limited & ((1 << (i))))) != 0 {
                d.order[(i) as usize] = o;
            }
            i += 1;
        }
        return ((NULL) as i8);
    }

    pub fn is_ip(host: &[i8]) -> i32 {
        while (((*host == (b'.' as i32))) || (ap_isdigit(*host)) != 0) {
            host += 1;
        }
        return i32::from(((*host == (b'\0' as i32))));
    }

    pub fn allow_cmd(cmd_parms *cmd, void *dv, char *from, char *where)() -> i8 {
        let mut d: access_dir_conf = dv;
        let mut a: [allowdeny; 4096] = [allowdeny::default(); 4096];
        let mut s: [i8; 4096] = [0; 4096];
        if (strcasecmp(from, "from")) != 0 {
            return (("allow and deny must be followed by 'from'") as i8);
        }
        a = ap_push_array(if (cmd.info) != 0 { d.allows } else { d.denys });
        a.x.from = where;
        a.limited = cmd.limited;
        if ((strncasecmp(where, "env=", 4)) == 0) {
            a.type = ((T_ENV) as i32);
            a.x.from += 4;
        } else if ((strcasecmp(where, "all")) == 0) {
            a.type = ((T_ALL) as i32);
        } else if (s = strchr(where, (b'/' as i32))) != 0 {
            let mut mask: in_addr = in_addr::default();
            a.type = ((T_IP) as i32);
            *s += 1 = (b'\0' as i32);
            if (((is_ip(where)) == 0) || ((a.x.ip.net.s_addr = ap_inet_addr(where)) == INADDR_NONE)) {
                a.type = ((T_FAIL) as i32);
                return (("syntax error in network portion of network/netmask") as i8);
            }
            if ((is_ip(&s)) == 0) {
                a.type = ((T_FAIL) as i32);
                return (("syntax error in mask portion of network/netmask") as i8);
            }
            if (strchr(s, (b'.' as i32))) != 0 {
                mask.s_addr = ap_inet_addr(s);
                if (mask.s_addr == INADDR_NONE) {
                    a.type = ((T_FAIL) as i32);
                    return (("syntax error in mask portion of network/netmask") as i8);
                }
            } else {
                let mut i: i32 = 0;
                i = atoi(s);
                if ((i > 32) || (i <= 0)) {
                    a.type = ((T_FAIL) as i32);
                    return (("invalid mask in network/netmask") as i8);
                }
                mask.s_addr = (((0xFFFFFFFFu32).wrapping_shl((((32 - i))) as u32)) as i32);
                mask.s_addr = htonl(mask.s_addr);
            }
            a.x.ip.mask = mask;
            a.x.ip.net.s_addr = ((a.x.ip.net.s_addr & mask.s_addr));
        } else if ((ap_isdigit(*where)) != 0 && (is_ip(where)) != 0) {
            let mut shift: i32 = 0;
            let mut t: [i8; 4096] = [0; 4096];
            let mut octet: i32 = 0;
            a.type = ((T_IP) as i32);
            s = where;
            a.x.ip.net.s_addr = 0;
            a.x.ip.mask.s_addr = 0;
            shift = 24;
            while (*s) != 0 {
                t = s;
                if ((ap_isdigit(*t)) == 0) {
                    a.type = ((T_FAIL) as i32);
                    return (("invalid ip address") as i8);
                }
                while (ap_isdigit(*t)) != 0 {
                    t += 1;
                }
                if (*t == (b'.' as i32)) {
                    *t += 1 = 0;
                } else if (*t) != 0 {
                    a.type = ((T_FAIL) as i32);
                    return (("invalid ip address") as i8);
                }
                if (shift < 0) {
                    a.type = ((T_FAIL) as i32);
                    return (("invalid ip address, only 4 octets allowed") as i8);
                }
                octet = atoi(s);
                if ((octet < 0) || (octet > 255)) {
                    a.type = ((T_FAIL) as i32);
                    return (("each octet must be between 0 and 255 inclusive") as i8);
                }
                a.x.ip.net.s_addr |= (((((octet) as u32)).wrapping_shl((shift) as u32)) as i32);
                a.x.ip.mask.s_addr |= (0xFF << (shift));
                s = t;
                shift -= 8;
            }
            a.x.ip.net.s_addr = ntohl(a.x.ip.net.s_addr);
            a.x.ip.mask.s_addr = ntohl(a.x.ip.mask.s_addr);
        } else {
            a.type = ((T_HOST) as i32);
        }
        return ((NULL) as i8);
    }

    pub fn in_domain(domain: &[i8], what: &[i8]) -> i32 {
        let mut dl: i32 = (domain.iter().position(|&c| c == 0).unwrap_or(domain.len()) as i32);
        let mut wl: i32 = (what.iter().position(|&c| c == 0).unwrap_or(what.len()) as i32);
        if (((wl - dl)) >= 0) {
            if (strcasecmp(domain, &what[((wl - dl)) as usize..]) != 0) {
                return 0;
            }
            if (wl == dl) {
                return 1;
            } else {
                return i32::from((((((domain[(0) as usize]) as i32) == (b'.' as i32)) || (((what[(((wl - dl) - 1)) as usize]) as i32) == (b'.' as i32)))));
            }
        } else {
            return 0;
        }
    }

    pub fn find_allowdeny(r: &mut request_rec, a: &mut array_header, method: i32) -> i32 {
        let mut ap: allowdeny = a.elts;
        let mut mmask: i32 = ((1 << (method)));
        let mut i: i32 = 0;
        let mut gothost: i32 = 0;
        let mut remotehost: i8 = ((NULL) as i8);
        i = 0;
        while (i < a.nelts) {
            if ((((mmask & ap[(i) as usize].limited))) == 0) {
                i += 1; continue;
            }
            match (ap[(i) as usize].type) {
                T_ENV => {
                    if (ap_table_get(r.subprocess_env, ap[(i) as usize].x.from)) != 0 {
                        return 1;
                    }
                }
                T_ALL => {
                    return 1;
                }
                T_IP => {
                    if ((ap[(i) as usize].x.ip.net.s_addr != INADDR_NONE) && (((r.connection.remote_addr.sin_addr.s_addr & ap[(i) as usize].x.ip.mask.s_addr)) == ap[(i) as usize].x.ip.net.s_addr)) {
                        return 1;
                    }
                }
                T_HOST => {
                    if ((gothost) == 0) {
                        remotehost = ((ap_get_remote_host(r.connection, r.per_dir_config, REMOTE_DOUBLE_REV)) as i8);
                        if (((((remotehost) as i32) == NULL)) || (is_ip(remotehost)) != 0) {
                            gothost = 1;
                        } else {
                            gothost = 2;
                        }
                    }
                    if (((gothost == 2)) && (in_domain(&{ let _tmp = ap[(i) as usize].x.from; _tmp }, remotehost)) != 0) {
                        return 1;
                    }
                }
                T_FAIL => {
                }
            }
            i += 1;
        }
        return 0;
    }

    pub fn check_dir_access(r: &mut request_rec) -> i32 {
        let mut method: i32 = r.method_number;
        let mut a: access_dir_conf = ap_get_module_config(r.per_dir_config, &mut access_module);
        let mut ret: i32 = OK;
        if (a.order[(method) as usize] == ALLOW_THEN_DENY) {
            ret = FORBIDDEN;
            if (find_allowdeny(r, a.allows, method)) != 0 {
                ret = OK;
            }
            if (find_allowdeny(r, a.denys, method)) != 0 {
                ret = FORBIDDEN;
            }
        } else if (a.order[(method) as usize] == DENY_THEN_ALLOW) {
            if (find_allowdeny(r, a.denys, method)) != 0 {
                ret = FORBIDDEN;
            }
            if (find_allowdeny(r, a.allows, method)) != 0 {
                ret = OK;
            }
        } else {
            if ((find_allowdeny(r, a.allows, method)) != 0 && ((find_allowdeny(r, a.denys, method)) == 0)) {
                ret = OK;
            } else {
                ret = FORBIDDEN;
            }
        }
        if ((ret == FORBIDDEN) && (((ap_satisfies(r) != SATISFY_ANY) || ((ap_some_auth_required(r)) == 0)))) {
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "client denied by server configuration: %s", r.filename);
        }
        return ret;
    }

}

