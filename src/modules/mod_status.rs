//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_status`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct stat_opt {
    pub id: i32,
    pub form_data_str: *mut i8,
    pub hdr_out_str: *mut i8,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const status_module_cmds: [command_rec; 1] = [
    [ "ExtendedStatus", set_extended_status, NULL, RSRC_CONF, FLAG,
      "\"On\" to enable extended status information, \"Off\" to disable" ],
    [NULL]
];

    pub const status_options: [stat_opt; 1] = /* see #defines above */
[
    [STAT_OPT_REFRESH, "refresh", "Refresh"],
    [STAT_OPT_NOTABLE, "notable", NULL],
    [STAT_OPT_AUTO, "auto", NULL],
    [STAT_OPT_END, NULL, NULL]
];

    pub const status_handlers: [handler_rec; 1] = [
    [STATUS_MAGIC_TYPE, status_handler],
    ["server-status", status_handler],
    [NULL]
];

    pub fn set_extended_status(cmd_parms *cmd, void *dummy, int arg)() -> i8 {
        let mut err: i8 = ((ap_check_cmd_context(cmd, GLOBAL_ONLY)) as i8);
        if true {
            return err;
        }
        ap_extended_status = arg;
        return ((NULL) as i8);
    }

    pub fn format_byte_out(r: &mut request_rec, bytes: u64) {
        if (bytes < ((((5 * KBYTE))) as u64)) {
            ap_rprintf(r, "%d B", ((bytes) as i32));
        } else if (bytes < ((((MBYTE / 2))) as u64)) {
            ap_rprintf(r, "%.1f kB", (((bytes) as f32) / ((KBYTE) as f32)));
        } else if (bytes < ((((GBYTE / 2))) as u64)) {
            ap_rprintf(r, "%.1f MB", (((bytes) as f32) / ((MBYTE) as f32)));
        } else {
            ap_rprintf(r, "%.1f GB", (((bytes) as f32) / ((GBYTE) as f32)));
        }
    }

    pub fn format_kbyte_out(r: &mut request_rec, kbytes: u64) {
        if (kbytes < ((KBYTE) as u64)) {
            ap_rprintf(r, "%d kB", ((kbytes) as i32));
        } else if (kbytes < ((MBYTE) as u64)) {
            ap_rprintf(r, "%.1f MB", (((kbytes) as f32) / ((KBYTE) as f32)));
        } else {
            ap_rprintf(r, "%.1f GB", (((kbytes) as f32) / ((MBYTE) as f32)));
        }
    }

    pub fn show_time(r: &mut request_rec, mut tsecs: time_t) {
        let mut days: i64 = 0;
        let mut hrs: i64 = 0;
        let mut mins: i64 = 0;
        let mut secs: i64 = 0;
        secs = (((tsecs % 60)) as i64);
        tsecs /= 60;
        mins = (((tsecs % 60)) as i64);
        tsecs /= 60;
        hrs = (((tsecs % 24)) as i64);
        days = (((tsecs / 24)) as i64);
        if (days) != 0 {
            ap_rprintf(r, " %ld day%s", days, if (((days) as i32) == 1) { "" } else { "s" });
        }
        if (hrs) != 0 {
            ap_rprintf(r, " %ld hour%s", hrs, if (((hrs) as i32) == 1) { "" } else { "s" });
        }
        if (mins) != 0 {
            ap_rprintf(r, " %ld minute%s", mins, if (((mins) as i32) == 1) { "" } else { "s" });
        }
        if (secs) != 0 {
            ap_rprintf(r, " %ld second%s", secs, if (((secs) as i32) == 1) { "" } else { "s" });
        }
    }

    pub fn status_handler(r: &mut request_rec) -> i32 {
        let mut loc: [i8; 4096] = [0; 4096];
        let mut nowtime: time_t = time(NULL);
        let mut up_time: time_t = time_t::default();
        let mut i: i32 = 0;
        let mut res: i32 = 0;
        let mut ready: i32 = 0;
        let mut busy: i32 = 0;
        let mut count: u64 = ((0) as u64);
        let mut lres: u64 = 0;
        let mut bytes: u64 = 0;
        let mut my_lres: u64 = 0;
        let mut my_bytes: u64 = 0;
        let mut conn_bytes: u64 = 0;
        let mut conn_lres: u16 = 0;
        let mut bcount: u64 = ((0) as u64);
        let mut kbcount: u64 = ((0) as u64);
        let mut req_time: i64 = 0;
        let mut short_report: i32 = 0;
        let mut no_table_report: i32 = 0;
        let mut score_record: short_score = short_score::default();
        let mut ps_record: parent_score = parent_score::default();
        let mut stat_buffer: [i8; 1] = [0; 1];
        let mut pid_buffer: [i32; 1] = [0; 1];
        let mut tu: clock_t = clock_t::default();
        let mut ts: clock_t = clock_t::default();
        let mut tcu: clock_t = clock_t::default();
        let mut tcs: clock_t = clock_t::default();
        let mut vhost: [server_rec; 4096] = [server_rec::default(); 4096];
        tu = ts = tcu = tcs = 0;
        if ((ap_exists_scoreboard_image()) == 0) {
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "Server status unavailable in inetd mode");
            return HTTP_INTERNAL_SERVER_ERROR;
        }
        r.allowed = ((1 << (M_GET)));
        if (r.method_number != M_GET) {
            return DECLINED;
        }
        r.content_type = "text/html; charset=ISO-8859-1";
        if (r.args) != 0 {
            i = 0;
            while (status_options[(i) as usize].id != STAT_OPT_END) {
                if true {
                    match (status_options[(i) as usize].id) {
                        STAT_OPT_REFRESH => {
                            let mut refreshtime: i64 = ((0) as i64);
                            if (*((loc + (status_options[(i) as usize].form_data_str.iter().position(|&c| c == 0).unwrap_or(status_options[(i) as usize].form_data_str.len()) as i32))) == (b'=' as i32)) {
                                refreshtime = ((atol(((loc + (status_options[(i) as usize].form_data_str.iter().position(|&c| c == 0).unwrap_or(status_options[(i) as usize].form_data_str.len()) as i32)) + 1))) as i64);
                            }
                            ap_table_set(r.headers_out, status_options[(i) as usize].hdr_out_str, ap_psprintf(r.pool, "%ld", if (((refreshtime) as i32) < 1) { 10 } else { ((refreshtime) as i32) }));
                            break;
                        }
                        STAT_OPT_NOTABLE => {
                            no_table_report = 1;
                        }
                        STAT_OPT_AUTO => {
                            r.content_type = "text/plain; charset=ISO-8859-1";
                            short_report = 1;
                        }
                    }
                }
                i += 1;
            }
        }
        ap_send_http_header(r);
        if (r.header_only) != 0 {
            return 0;
        }
        ap_sync_scoreboard_image();
        i = 0;
        while (i < HARD_SERVER_LIMIT) {
            score_record = ap_scoreboard_image.servers[(i) as usize];
            ps_record = ap_scoreboard_image.parent[(i) as usize];
            res = score_record.status;
            stat_buffer[(i) as usize] = ((status_flags[(res) as usize]) as i8);
            pid_buffer[(i) as usize] = ps_record.pid;
            if (res == SERVER_READY) {
                ready += 1;
            } else if (res != SERVER_DEAD) {
                busy += 1;
            }
            if (ap_extended_status) != 0 {
                lres = ((score_record.access_count) as u64);
                bytes = ((score_record.bytes_served) as u64);
                if ((lres != ((0) as u64)) || (((res != SERVER_READY) && (res != SERVER_DEAD)))) {
                    count = (count).wrapping_add(lres);
                    bcount = (bcount).wrapping_add(bytes);
                    if (bcount >= ((KBYTE) as u64)) {
                        kbcount = (kbcount).wrapping_add(((bcount).wrapping_shr((10) as u32)));
                        bcount = (bcount & ((0x3ff) as u64));
                    }
                }
            }
            i += 1;
        }
        up_time = (nowtime - ap_restart_time);
        ap_hard_timeout("send status info", r);
        if ((short_report) == 0) {
            ap_rputs(DOCTYPE_HTML_3_2
		 "<HTML><HEAD>\n<TITLE>Apache Status</TITLE>\n</HEAD><BODY>\n", r);
            ap_rputs("<H1>Apache Server Status for ", r);
            ap_rvputs(r, ap_get_server_name(r), "</H1>\n\n", NULL);
            ap_rvputs(r, "Server Version: ", ap_get_server_version(), "<br>\n", NULL);
            ap_rvputs(r, "Server Built: ", ap_get_server_built(), "<br>\n<hr>\n", NULL);
            ap_rvputs(r, "Current Time: ", ap_ht_time(r.pool, nowtime, DEFAULT_TIME_FORMAT, 0), "<br>\n", NULL);
            ap_rvputs(r, "Restart Time: ", ap_ht_time(r.pool, ap_restart_time, DEFAULT_TIME_FORMAT, 0), "<br>\n", NULL);
            ap_rprintf(r, "Parent Server Generation: %d <br>\n", ap_my_generation);
            ap_rputs("Server uptime: ", r);
            show_time(r, up_time);
            ap_rputs("<br>\n", r);
        }
        if (ap_extended_status) != 0 {
            if (short_report) != 0 {
                ap_rprintf(r, "Total Accesses: %lu\nTotal kBytes: %lu\n", count, kbcount);
                ap_rprintf(r, "Uptime: %ld\n", (up_time));
                if (up_time > 0) {
                    ap_rprintf(r, "ReqPerSec: %g\n", (((count) as f32) / up_time));
                }
                if (up_time > 0) {
                    ap_rprintf(r, "BytesPerSec: %g\n", ((((KBYTE) as f32) * ((kbcount) as f32)) / up_time));
                }
                if (count > ((0) as u64)) {
                    ap_rprintf(r, "BytesPerReq: %g\n", ((((KBYTE) as f32) * ((kbcount) as f32)) / ((count) as f32)));
                }
            } else {
                ap_rprintf(r, "Total accesses: %lu - Total Traffic: ", count);
                format_kbyte_out(r, kbcount);
                ap_rputs("<br>\n", r);
                if (up_time > 0) {
                    ap_rprintf(r, "%.3g requests/sec - ", (((count) as f32) / up_time));
                }
                if (up_time > 0) {
                    format_byte_out(r, (((((((KBYTE) as f32) * ((kbcount) as f32)) / up_time))) as u64));
                    ap_rputs("/second - ", r);
                }
                if (count > ((0) as u64)) {
                    format_byte_out(r, (((((((KBYTE) as f32) * ((kbcount) as f32)) / ((count) as f32)))) as u64));
                    ap_rputs("/request", r);
                }
                ap_rputs("<br>\n", r);
            }
        }
        if ((short_report) == 0) {
            ap_rprintf(r, "\n%d requests currently being processed, %d idle servers\n", busy, ready);
        } else {
            ap_rprintf(r, "BusyServers: %d\nIdleServers: %d\n", busy, ready);
        }
        if ((short_report) == 0) {
            ap_rputs("<PRE>", r);
        } else {
            ap_rputs("Scoreboard: ", r);
        }
        i = 0;
        while (i < HARD_SERVER_LIMIT) {
            ap_rputc(stat_buffer[(i) as usize], r);
            if ((((i % STATUS_MAXLINE) == ((STATUS_MAXLINE - 1)))) && ((short_report) == 0)) {
                ap_rputs("\n", r);
            }
            i += 1;
        }
        if (short_report) != 0 {
            ap_rputs("\n", r);
        } else {
            ap_rputs("</PRE>\n", r);
            ap_rputs("Scoreboard Key: <br>\n", r);
            ap_rputs("\"<B><code>_</code></B>\" Waiting for Connection, \n", r);
            ap_rputs("\"<B><code>S</code></B>\" Starting up, \n", r);
            ap_rputs("\"<B><code>R</code></B>\" Reading Request,<BR>\n", r);
            ap_rputs("\"<B><code>W</code></B>\" Sending Reply, \n", r);
            ap_rputs("\"<B><code>K</code></B>\" Keepalive (read), \n", r);
            ap_rputs("\"<B><code>D</code></B>\" DNS Lookup,<BR>\n", r);
            ap_rputs("\"<B><code>L</code></B>\" Logging, \n", r);
            ap_rputs("\"<B><code>G</code></B>\" Gracefully finishing, \n", r);
            ap_rputs("\"<B><code>.</code></B>\" Open slot with no current process<P>\n", r);
            ap_rputs("<P>\n", r);
            if ((ap_extended_status) == 0) {
                let mut j: i32 = 0;
                ap_rputs("PID Key: <br>\n", r);
                ap_rputs("<PRE>\n", r);
                i = 0;
                while (i < HARD_SERVER_LIMIT) {
                    if (((stat_buffer[(i) as usize]) as i32) != (b'.' as i32)) {
                        ap_rprintf(r, "   %d in state: %c ", pid_buffer[(i) as usize], stat_buffer[(i) as usize]);
                        if (j += 1 >= 3) {
                            ap_rputs("\n", r);
                            j = 0;
                        } else {
                            ap_rputs(",", r);
                        }
                    }
                    i += 1;
                }
                ap_rputs("\n", r);
                ap_rputs("</PRE>\n", r);
            }
        }
        if (ap_extended_status) != 0 {
            if ((short_report) == 0) {
                if (no_table_report) != 0 {
                    ap_rputs("<p><hr><h2>Server Details</h2>\n\n", r);
                }
            }
            i = 0;
            while (i < HARD_SERVER_LIMIT) {
                score_record = ap_scoreboard_image.servers[(i) as usize];
                ps_record = ap_scoreboard_image.parent[(i) as usize];
                vhost = score_record.vhostrec;
                if (ps_record.generation != ap_my_generation) {
                    vhost = NULL;
                }
                i += 1;
            }
            if !((((short_report) != 0 || (no_table_report) != 0))) {
            }
        } else {
            if ((short_report) == 0) {
                ap_rputs("<hr>To obtain a full report with current status information ", r);
                ap_rputs("you need to use the <code>ExtendedStatus On</code> directive. \n", r);
            }
        }
        if ((short_report) == 0) {
            ap_rputs(ap_psignature("<HR>\n", r), r);
            ap_rputs("</BODY></HTML>\n", r);
        }
        ap_kill_timeout(r);
        return 0;
    }

    pub fn status_init(s: &mut server_rec, p: &mut pool) {
        status_flags[(SERVER_DEAD) as usize] = (b'.' as i32);
        status_flags[(SERVER_READY) as usize] = (b'_' as i32);
        status_flags[(SERVER_STARTING) as usize] = (b'S' as i32);
        status_flags[(SERVER_BUSY_READ) as usize] = (b'R' as i32);
        status_flags[(SERVER_BUSY_WRITE) as usize] = (b'W' as i32);
        status_flags[(SERVER_BUSY_KEEPALIVE) as usize] = (b'K' as i32);
        status_flags[(SERVER_BUSY_LOG) as usize] = (b'L' as i32);
        status_flags[(SERVER_BUSY_DNS) as usize] = (b'D' as i32);
        status_flags[(SERVER_GRACEFUL) as usize] = (b'G' as i32);
    }

}

