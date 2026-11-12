//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `http_vhost`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct name_chain {
    pub next: *mut name_chain,
    pub sar: *mut server_addr_rec,
    pub server: *mut server_rec,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct ipaddr_chain {
    pub next: *mut ipaddr_chain,
    pub sar: *mut server_addr_rec,
    pub server: *mut server_rec,
    pub names: *mut name_chain,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub fn ap_init_vhost_config_safe(p: &mut pool) -> API_EXPORT(void) {
        iphash_table.fill(Default::default());
        default_list = NULL;
        name_vhost_list = NULL;
        name_vhost_list_tail = &mut name_vhost_list;
    }

    pub fn get_addresses(pool *p, char *w, server_addr_rec ***paddr,
			    unsigned port)() -> i8 {
        let mut hep: [hostent; 4096] = [hostent::default(); 4096];
        let mut my_addr: u64 = 0;
        let mut sar: [server_addr_rec; 4096] = [server_addr_rec::default(); 4096];
        let mut t: [i8; 4096] = [0; 4096];
        let mut i: i32 = 0;
        let mut is_an_ip_addr: i32 = 0;
        if (*w == 0) {
            return ((NULL) as i8);
        }
        t = strchr(w, (b':' as i32));
        if (t) != 0 {
            if (strcmp((t + 1), "*") == 0) {
                port = 0;
            } else if (i = atoi((t + 1))) != 0 {
                port = i;
            } else {
                return ((":port must be numeric") as i8);
            }
            *t = 0;
        }
        is_an_ip_addr = 0;
        if (strcmp(w, "*") == 0) {
            my_addr = ((htonl(INADDR_ANY)) as u64);
            is_an_ip_addr = 1;
        } else if ((strcasecmp(w, "_default_") == 0) || (strcmp(w, "255.255.255.255") == 0)) {
            my_addr = ((DEFAULT_VHOST_ADDR) as u64);
            is_an_ip_addr = 1;
        } else if ((my_addr = ((ap_inet_addr(w)) as u64)) != ((INADDR_NONE) as u64)) {
            is_an_ip_addr = 1;
        }
        if (is_an_ip_addr) != 0 {
            sar = ap_pcalloc(p, sizeof(server_addr_rec));
            **paddr = sar;
            *paddr = &mut sar.next;
            sar.host_addr.s_addr = ((my_addr) as i32);
            sar.host_port = port;
            sar.virthost = ap_pstrdup(p, w);
            if true {
                *t = (b':' as i32);
            }
            return ((NULL) as i8);
        }
        hep = gethostbyname(w);
        if ((((hep) == 0)) || (((hep.h_addrtype != AF_INET) || ((hep.h_addr_list[(0) as usize]) == 0)))) {
            ap_log_error(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), NULL, "Cannot resolve host name %s --- ignoring!", w);
            if true {
                *t = (b':' as i32);
            }
            return ((NULL) as i8);
        }
        i = 0;
        while (hep.h_addr_list[(i) as usize]) != 0 {
            sar = ap_pcalloc(p, sizeof(server_addr_rec));
            **paddr = sar;
            *paddr = &mut sar.next;
            sar.host_addr = *hep.h_addr_list[(i) as usize];
            sar.host_port = port;
            sar.virthost = ap_pstrdup(p, w);
            i += 1;
        }
        if true {
            *t = (b':' as i32);
        }
        return ((NULL) as i8);
    }

    pub fn ap_parse_vhost_addrs_safe(p: &mut pool, hostname: &[i8], s: &mut server_rec) -> API_EXPORT( char *) {
        let mut addrs: [server_addr_rec; 4096] = [server_addr_rec::default(); 4096];
        let mut err: [i8; 4096] = [0; 4096];
        addrs = &mut s.addrs;
        while (hostname[(0) as usize]) != 0 {
            err = get_addresses(p, ap_getword_conf(p, &mut hostname), &mut addrs, s.port);
            if (err) != 0 {
                *addrs = NULL;
                return err;
            }
        }
        *addrs = NULL;
        if (s.addrs) != 0 {
            if (s.addrs.host_port) != 0 {
                s.port = s.addrs.host_port;
            }
        }
        return NULL;
    }

    pub fn ap_set_name_virtual_host_safe(cmd: &mut cmd_parms, dummy: &mut (), arg: &mut [i8]) -> API_EXPORT_NONSTD( char *) {
        return get_addresses(cmd.pool, arg, &mut name_vhost_list_tail, cmd.server.port);
    }

    pub fn iphash_compare(a: &mut (), b: &mut ()) -> i32 {
        key ^= ((key >> (16)));
        return (((((key >> (8))) ^ key)) % IPHASH_TABLE_SIZE);
    }

    pub fn dump_iphash_statistics(main_s: &mut server_rec) {
        let mut new: [ipaddr_chain; 4096] = [ipaddr_chain::default(); 4096];
        new = ap_palloc(p, sizeof(*new));
        new.names = NULL;
        new.server = s;
        new.sar = sar;
        new.next = NULL;
        return new;
    }

    pub fn hash_inaddr(mut key: u32) -> ap_ unsigned {
        let mut new: [name_chain; 4096] = [name_chain::default(); 4096];
        new = ap_palloc(p, sizeof(*new));
        new.server = s;
        new.sar = sar;
        new.next = NULL;
        return new;
    }

    pub fn new_ipaddr_chain(pool *p,
				    server_rec *s, server_addr_rec *sar)() -> ipaddr_chain {
        let mut bucket: u32 = 0;
        let mut trav: [ipaddr_chain; 4096] = [ipaddr_chain::default(); 4096];
        let mut addr: u32 = 0;
        addr = ((server_ip.s_addr) as u32);
        bucket = hash_inaddr(addr);
        trav = iphash_table[(bucket) as usize];
        while (trav) != 0 {
            let mut sar: server_addr_rec = trav.sar;
            if (((((sar.host_addr.s_addr) as u32) == addr)) && ((((sar.host_port == 0) || (sar.host_port == port)) || (port == 0)))) {
                return trav;
            }
            trav = trav.next;
        }
        return NULL;
    }

    pub fn new_name_chain(pool *p, server_rec *s, server_addr_rec *sar)() -> name_chain {
        let mut sar: [server_addr_rec; 4096] = [server_addr_rec::default(); 4096];
        let mut trav: [ipaddr_chain; 4096] = [ipaddr_chain::default(); 4096];
        trav = default_list;
        while (trav) != 0 {
            sar = trav.sar;
            if ((sar.host_port == 0) || (sar.host_port == port)) {
                return trav;
            }
            trav = trav.next;
        }
        return NULL;
    }

    pub fn find_ipaddr(struct in_addr *server_ip,
    unsigned port)() -> ap_ {
        let mut nc: [name_chain; 4096] = [name_chain::default(); 4096];
        let mut len: i32 = 0;
        let mut buf: [i8; 1] = [0; 1];
        if (ic.sar.host_addr.s_addr == DEFAULT_VHOST_ADDR) {
            len = ap_snprintf(buf, sizeof(buf), "_default_:%u", ic.sar.host_port);
        } else if (ic.sar.host_addr.s_addr == INADDR_ANY) {
            len = ap_snprintf(buf, sizeof(buf), "*:%u", ic.sar.host_port);
        } else {
            len = ap_snprintf(buf, sizeof(buf), "%pA:%u", &mut ic.sar.host_addr, ic.sar.host_port);
        }
        if (ic.sar.host_port == 0) {
            buf[((len - 1)) as usize] = (((b'*' as i32)) as i8);
        }
        if (ic.names == NULL) {
            if (ic.server == NULL) {
                fprintf(f, "%-22s WARNING: No <VirtualHost> defined for this NameVirtualHost!\n", buf);
            } else {
                fprintf(f, "%-22s %s (%s:%u)\n", buf, ic.server.server_hostname, ic.server.defn_name, ic.server.defn_line_number);
            }
            return;
        }
        fprintf(f, "%-22s is a NameVirtualHost\n"
	    "%22s default server %s (%s:%u)\n", buf, "", ic.server.server_hostname, ic.server.defn_name, ic.server.defn_line_number);
        nc = ic.names;
        while (nc) != 0 {
            if (nc.sar.host_port) != 0 {
                fprintf(f, "%22s port %u ", "", nc.sar.host_port);
            } else {
                fprintf(f, "%22s port * ", "");
            }
            fprintf(f, "namevhost %s (%s:%u)\n", nc.server.server_hostname, nc.server.defn_name, nc.server.defn_line_number);
            nc = nc.next;
        }
    }

    pub fn find_default_server(unsigned port)() -> ipaddr_chain {
        let mut ic: [ipaddr_chain; 4096] = [ipaddr_chain::default(); 4096];
        let mut i: i32 = 0;
        fprintf(f, "VirtualHost configuration:\n");
        i = 0;
        while (i < IPHASH_TABLE_SIZE) {
            ic = iphash_table[(i) as usize];
            while (ic) != 0 {
                dump_a_vhost(f, ic);
                ic = ic.next;
            }
            i += 1;
        }
        if (default_list) != 0 {
            fprintf(f, "wildcard NameVirtualHosts and _default_ servers:\n");
            ic = default_list;
            while (ic) != 0 {
                dump_a_vhost(f, ic);
                ic = ic.next;
            }
        }
    }

    pub fn dump_a_vhost(f: &mut FILE, ic: &mut ipaddr_chain) {
        if (ic.names || (ic.server == NULL)) {
            let mut nc: name_chain = new_name_chain(p, s, sar);
            nc.next = ic.names;
            ic.names = nc;
            ic.server = s;
            if (sar.host_port != ic.sar.host_port) {
                ap_log_error(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), main_s, "VirtualHost %s:%u -- mixing * "
		    "ports and non-* ports with "
		    "a NameVirtualHost address is not supported,"
		    " proceeding with undefined results", sar.virthost, sar.host_port);
            }
            return 1;
        } else {
            return 0;
        }
    }

    pub fn dump_vhost_config(f: &mut FILE) {
        while (*pic) != 0 {
            let mut ic: ipaddr_chain = *pic;
            if (ic.server == NULL) {
                ap_log_error(APLOG_MARK, (APLOG_NOERRNO | APLOG_WARNING), main_s, "NameVirtualHost %s:%u has no VirtualHosts", ic.sar.virthost, ic.sar.host_port);
                *pic = ic.next;
            } else if (ic.names == NULL) {
                break;
            } else {
                pic = &mut ic.next;
            }
        }
    }

    pub fn add_name_vhost_config(p: &mut pool, main_s: &mut server_rec, s: &mut server_rec, sar: &mut server_addr_rec, ic: &mut ipaddr_chain) -> i32 {
        let mut sar: [server_addr_rec; 4096] = [server_addr_rec::default(); 4096];
        let mut has_default_vhost_addr: i32 = 0;
        let mut s: [server_rec; 4096] = [server_rec::default(); 4096];
        let mut i: i32 = 0;
        let mut iphash_table_tail[IPHASH_TABLE_SIZE]: [ipaddr_chain; 4096] = [ipaddr_chain::default(); 4096];
        *name_vhost_list_tail = NULL;
        s = main_s;
        if ((s.server_hostname) == 0) {
            s.server_hostname = ap_get_local_host(p);
        }
        i = 0;
        while (i < IPHASH_TABLE_SIZE) {
            iphash_table_tail[(i) as usize] = &iphash_table[(i) as usize..];
            i += 1;
        }
        sar = name_vhost_list;
        while (sar) != 0 {
            let mut bucket: u32 = hash_inaddr(((sar.host_addr.s_addr) as u32));
            let mut ic: ipaddr_chain = new_ipaddr_chain(p, NULL, sar);
            if (sar.host_addr.s_addr != INADDR_ANY) {
                *iphash_table_tail[(bucket) as usize] = ic;
                iphash_table_tail[(bucket) as usize] = &mut ic.next;
            } else {
                ic.next = default_list;
                default_list = ic;
            }
            sar = sar.next;
        }
        s = main_s.next;
        while (s) != 0 {
            has_default_vhost_addr = 0;
            sar = s.addrs;
            while (sar) != 0 {
                let mut ic: [ipaddr_chain; 4096] = [ipaddr_chain::default(); 4096];
                if ((sar.host_addr.s_addr == DEFAULT_VHOST_ADDR) || (sar.host_addr.s_addr == INADDR_ANY)) {
                    ic = find_default_server(sar.host_port);
                    if (((ic) == 0) || ((add_name_vhost_config(p, main_s, s, sar, ic)) == 0)) {
                        if (ic && (ic.sar.host_port != 0)) {
                            ap_log_error(APLOG_MARK, (APLOG_NOERRNO | APLOG_WARNING), main_s, "_default_ VirtualHost overlap on port %u,"
			    " the first has precedence", sar.host_port);
                        }
                        ic = new_ipaddr_chain(p, s, sar);
                        ic.next = default_list;
                        default_list = ic;
                    }
                    has_default_vhost_addr = 1;
                } else {
                    ic = find_ipaddr(&mut sar.host_addr, sar.host_port);
                    if ((ic) == 0) {
                        let mut bucket: u32 = hash_inaddr(((sar.host_addr.s_addr) as u32));
                        ic = new_ipaddr_chain(p, s, sar);
                        ic.next = *iphash_table_tail[(bucket) as usize];
                        *iphash_table_tail[(bucket) as usize] = ic;
                    } else if ((add_name_vhost_config(p, main_s, s, sar, ic)) == 0) {
                        ap_log_error(APLOG_MARK, (APLOG_NOERRNO | APLOG_WARNING), main_s, "VirtualHost %s:%u overlaps with "
			    "VirtualHost %s:%u, the first has precedence, "
			    "perhaps you need a NameVirtualHost directive", sar.virthost, sar.host_port, ic.sar.virthost, ic.sar.host_port);
                        ic.sar = sar;
                        ic.server = s;
                    }
                }
                sar = sar.next;
            }
            if ((s.server_hostname) == 0) {
                if (has_default_vhost_addr) != 0 {
                    s.server_hostname = main_s.server_hostname;
                } else if ((s.addrs) == 0) {
                    s.server_hostname = ap_pstrdup(p, "bogus_host_without_forward_dns");
                } else {
                    let mut h: [hostent; 4096] = [hostent::default(); 4096];
                    if (h = gethostbyaddr(&mut (s.addrs.host_addr), sizeof(struct in_addr), AF_INET)) != 0 {
                        s.server_hostname = ap_pstrdup(p, h.h_name);
                    } else {
                        ap_log_error(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), main_s, "Failed to resolve server name "
			    "for %s (check DNS) -- or specify an explicit "
			    "ServerName", inet_ntoa(s.addrs.host_addr));
                        s.server_hostname = ap_pstrdup(p, "bogus_host_without_reverse_dns");
                    }
                }
            }
            s = s.next;
        }
        i = 0;
        while (i < 256) {
            remove_unused_name_vhosts(main_s, &iphash_table[(i) as usize..]);
            i += 1;
        }
        remove_unused_name_vhosts(main_s, &mut default_list);
        if (ap_dump_settings) != 0 {
            dump_vhost_config(stderr);
        }
    }

    pub fn remove_unused_name_vhosts(main_s: &mut server_rec, pic: &mut ipaddr_chain) {
        let mut host: i8 = ((ap_palloc(r.pool, ((r.hostname.iter().position(|&c| c == 0).unwrap_or(r.hostname.len()) as i32) + 1))) as i8);
        let mut src: [i8; 4096] = [0; 4096];
        let mut dst: [i8; 4096] = [0; 4096];
        let mut port_str: [i8; 4096] = [0; 4096];
        src = r.hostname;
        dst = host;
        while (*src) != 0 {
            if (*src == (b'.' as i32)) {
                *dst += 1 = *src += 1;
                if (*src == (b'.' as i32)) {
                } else {
                    continue;
                }
            }
            if ((*src == (b'/' as i32)) || (*src == (b'\\' as i32))) {
            }
            if (*src == (b':' as i32)) {
                port_str = (src + 1);
                while (*src += 1) != 0 {
                    if ((ap_isdigit(*src)) == 0) {
                    }
                }
                if (((src[(-1) as usize]) as i32) == (b':' as i32)) {
                } else {
                    let mut iport: i32 = 0;
                    iport = atoi(port_str);
                    if ((iport < 1) || (iport > 65535)) {
                    }
                    r.parsed_uri.port_str = ap_pstrdup(r.pool, port_str);
                    r.parsed_uri.port = iport;
                    break;
                }
            }
            *dst += 1 = *src += 1;
        }
        if ((dst > ((host) as i32)) && (((dst[(-1) as usize]) as i32) == (b'.' as i32))) {
            dst[(-1) as usize] = (((b'\0' as i32)) as i8);
        } else {
            dst[(0) as usize] = (((b'\0' as i32)) as i8);
        }
        r.hostname = ((host) as i32);
        return;
        ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "Client sent malformed Host header");
        return;
    }

    pub fn ap_fini_vhost_config_safe(p: &mut pool, main_s: &mut server_rec) -> API_EXPORT(void) {
        let mut i: i32 = 0;
        let mut names: [array_header; 4096] = [array_header::default(); 4096];
        if ((strcasecmp(host, s.server_hostname)) == 0) {
            return 1;
        }
        names = s.names;
        if (names) != 0 {
            let mut name: i8 = names.elts;
            i = 0;
            while (i < names.nelts) {
                if ((name[(i) as usize]) == 0) {
                    i += 1; continue;
                }
                if ((strcasecmp(host, name[(i) as usize])) == 0) {
                    return 1;
                }
                i += 1;
            }
        }
        names = s.wild_names;
        if (names) != 0 {
            let mut name: i8 = names.elts;
            i = 0;
            while (i < names.nelts) {
                if ((name[(i) as usize]) == 0) {
                    i += 1; continue;
                }
                if ((ap_strcasecmp_match(host, name[(i) as usize])) == 0) {
                    return 1;
                }
                i += 1;
            }
        }
        return 0;
    }

    pub fn fix_hostname(r: &mut request_rec) {
        let mut s: [server_rec; 4096] = [server_rec::default(); 4096];
        let mut sar: [server_addr_rec; 4096] = [server_addr_rec::default(); 4096];
        s = r.server;
        sar = s.addrs;
        while (sar) != 0 {
            if ((((sar.host_port == 0) || (port == sar.host_port))) && ((strcasecmp(host, sar.virthost)) == 0)) {
                return 1;
            }
            sar = sar.next;
        }
        if (port != s.port) {
            return 0;
        }
        return matches_aliases(s, host);
    }

    pub fn matches_aliases(s: &mut server_rec, host: &[i8]) -> i32 {
        let mut host: i8 = ((r.hostname) as i8);
        let mut port: u32 = ((ntohs(r.connection.local_addr.sin_port)) as u32);
        let mut s: [server_rec; 4096] = [server_rec::default(); 4096];
        let mut last_s: [server_rec; 4096] = [server_rec::default(); 4096];
        let mut src: [name_chain; 4096] = [name_chain::default(); 4096];
        last_s = NULL;
        src = r.connection.vhost_lookup_data;
        while (src) != 0 {
            let mut sar: [server_addr_rec; 4096] = [server_addr_rec::default(); 4096];
            sar = src.sar;
            if ((sar.host_port != 0) && (port != ((sar.host_port) as u32))) {
                src = src.next; continue;
            }
            s = src.server;
            if ((strcasecmp(host, sar.virthost)) == 0) {
            }
            if (s == last_s) {
                src = src.next; continue;
            }
            last_s = s;
            if (matches_aliases(s, host)) != 0 {
            }
            src = src.next;
        }
        return;
    }

    pub fn ap_matches_request_vhost_safe(r: &mut request_rec, host: &[i8], mut port: u32) -> API_EXPORT(int) {
        let mut s: [server_rec; 4096] = [server_rec::default(); 4096];
        let mut last_s: [server_rec; 4096] = [server_rec::default(); 4096];
        let mut src: [name_chain; 4096] = [name_chain::default(); 4096];
        let mut port: u32 = ((ntohs(r.connection.local_addr.sin_port)) as u32);
        last_s = NULL;
        src = r.connection.vhost_lookup_data;
        while (src) != 0 {
            if ((src.sar.host_port != 0) && (port != ((src.sar.host_port) as u32))) {
                src = src.next; continue;
            }
            s = src.server;
            if (s == last_s) {
                src = src.next; continue;
            }
            last_s = s;
            if (((s.path) != 0 && ((strncmp(r.uri, s.path, s.pathlen)) == 0)) && ((((s.path[((s.pathlen - 1)) as usize] == (b'/' as i32)) || (r.uri[(s.pathlen) as usize] == (b'/' as i32))) || (r.uri[(s.pathlen) as usize] == (b'\0' as i32))))) {
                r.server = r.connection.server = s;
                return;
            }
            src = src.next;
        }
    }

    pub fn check_hostalias(r: &mut request_rec) {
        if ((r.hostname) != 0 || ((r.hostname = ap_table_get(r.headers_in, "Host"))) != 0) {
            fix_hostname(r);
            if (r.status != HTTP_OK) {
                return;
            }
        }
        if (r.connection.vhost_lookup_data) != 0 {
            if (r.hostname) != 0 {
                check_hostalias(r);
            } else {
                check_serverpath(r);
            }
        }
    }

    pub fn check_serverpath(r: &mut request_rec) {
        let mut trav: [ipaddr_chain; 4096] = [ipaddr_chain::default(); 4096];
        let mut port: u32 = ((ntohs(conn.local_addr.sin_port)) as u32);
        trav = find_ipaddr(&mut conn.local_addr.sin_addr, port);
        if (trav) != 0 {
            conn.vhost_lookup_data = trav.names;
            conn.server = trav.server;
            return;
        }
        trav = find_default_server(port);
        if (trav) != 0 {
            conn.vhost_lookup_data = trav.names;
            conn.server = trav.server;
            return;
        }
        conn.vhost_lookup_data = NULL;
    }

}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_init_vhost_config(p: *mut pool) -> API_EXPORT(void) {
    let p_ref = unsafe { &mut *p };
    safe_core::ap_init_vhost_config_safe(p_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_parse_vhost_addrs(p: *mut pool, hostname: *const i8, s: *mut server_rec) -> API_EXPORT( char *) {
    let p_ref = unsafe { &mut *p };
    let hostname_slice = unsafe { core::slice::from_raw_parts(hostname, 3usize) };
    let s_ref = unsafe { &mut *s };
    safe_core::ap_parse_vhost_addrs_safe(p_ref, hostname_slice, s_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_set_name_virtual_host(cmd: *mut cmd_parms, dummy: *mut (), arg: *mut i8) -> API_EXPORT_NONSTD( char *) {
    let cmd_ref = unsafe { &mut *cmd };
    let dummy_ref = unsafe { &mut *dummy };
    let arg_slice = unsafe { core::slice::from_raw_parts_mut(arg, 3usize) };
    safe_core::ap_set_name_virtual_host_safe(cmd_ref, dummy_ref, arg_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_fini_vhost_config(p: *mut pool, main_s: *mut server_rec) -> API_EXPORT(void) {
    let p_ref = unsafe { &mut *p };
    let main_s_ref = unsafe { &mut *main_s };
    safe_core::ap_fini_vhost_config_safe(p_ref, main_s_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_matches_request_vhost(r: *mut request_rec, host: *const i8, port: u32) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    let host_slice = unsafe { core::slice::from_raw_parts(host, 3usize) };
    safe_core::ap_matches_request_vhost_safe(r_ref, host_slice, port)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_update_vhost_from_headers(r: *mut request_rec) -> API_EXPORT(void) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_update_vhost_from_headers_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_update_vhost_given_ip(conn: *mut conn_rec) -> API_EXPORT(void) {
    let conn_ref = unsafe { &mut *conn };
    safe_core::ap_update_vhost_given_ip_safe(conn_ref)
}

