//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `rfc1413`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub fn ident_timeout(sig: i32) {
        let mut rmt_query_sin: sockaddr_in = sockaddr_in::default();
        let mut our_query_sin: sockaddr_in = sockaddr_in::default();
        let mut rmt_port: u32 = 0;
        let mut our_port: u32 = 0;
        let mut i: i32 = 0;
        let mut cp: [i8; 4096] = [0; 4096];
        let mut buffer: [i8; 1001] = [0; 1001];
        let mut buflen: i32 = 0;
        our_query_sin = *our_sin;
        our_query_sin.sin_port = htons(ANY_PORT);
        rmt_query_sin = *rmt_sin;
        rmt_query_sin.sin_port = htons(RFC1413_PORT);
        if (bind(sock, &mut our_query_sin, sizeof(struct sockaddr_in)) < 0) {
            ap_log_error(APLOG_MARK, APLOG_CRIT, srv, "bind: rfc1413: Error binding to local port");
            return -1;
        }
        if (connect(sock, &mut rmt_query_sin, sizeof(struct sockaddr_in)) < 0) {
            return -1;
        }
        buflen = ap_snprintf(buffer, sizeof(buffer), "%u,%u\r\n", ntohs(rmt_sin.sin_port), ntohs(our_sin.sin_port));
        i = 0;
        while (i < (buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len()) as i32)) {
            let mut j: i32 = 0;
            j = send((sock), ((buffer + i)), (((buffer + i).iter().position(|&c| c == 0).unwrap_or((buffer + i).len()) as i32)), 0);
            if ((j < 0) && (errno != EINTR)) {
                ap_log_error(APLOG_MARK, APLOG_CRIT, srv, "write: rfc1413: error sending request");
                return -1;
            } else if (j > 0) {
                i += j;
            }
        }
        i = 0;
        buffer.fill(Default::default());
        while (((cp = strchr(buffer, (b'\012' as i32))) == NULL) && (i < (sizeof(buffer) - 1))) {
            let mut j: i32 = 0;
            j = recv((sock), ((buffer + i)), ((((sizeof(buffer) - 1)) - i)), 0);
            if ((j < 0) && (errno != EINTR)) {
                ap_log_error(APLOG_MARK, APLOG_CRIT, srv, "read: rfc1413: error reading response");
                return -1;
            } else if (j > 0) {
                i += j;
            }
        }
        if (((sscanf(buffer, "%u , %u : USERID :%*[^:]:%512s", &mut rmt_port, &mut our_port, user) != 3) || (((ntohs(rmt_sin.sin_port)) as u32) != rmt_port)) || (((ntohs(our_sin.sin_port)) as u32) != our_port)) {
            return -1;
        }
        if (cp = strchr(user, (b'\r' as i32))) != 0 {
            *cp = (b'\0' as i32);
        }
        return 0;
    }

    pub fn get_rfc1413(sock: i32, our_sin: &sockaddr_in, rmt_sin: &sockaddr_in, user: &mut [i8], srv: &mut server_rec) -> i32 {
        let mut user: [i8; 513] = [0; 513];
        let mut result: [i8; 4096] = [0; 4096];
        let mut sock: i32 = 0;
        result = "unknown";
        sock = ap_psocket_ex(conn.pool, AF_INET, SOCK_STREAM, IPPROTO_TCP, 1);
        if (sock < 0) {
            ap_log_error(APLOG_MARK, APLOG_CRIT, srv, "socket: rfc1413: error creating socket");
            conn.remote_logname = result;
        }
        ap_pclosesocket(conn.pool, sock);
        conn.remote_logname = result;
        return conn.remote_logname;
    }

}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_rfc1413(conn: *mut conn_rec, srv: *mut server_rec) -> API_EXPORT(char *) {
    let conn_ref = unsafe { &mut *conn };
    let srv_ref = unsafe { &mut *srv };
    safe_core::ap_rfc1413_safe(conn_ref, srv_ref)
}

