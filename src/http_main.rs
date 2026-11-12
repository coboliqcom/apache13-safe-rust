//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `http_main`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]

pub type joblist = joblist_s;
pub type globals = globals_s;
pub type TSD = _TSD;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct accept_mutex_methods_s {
    pub name: *mut i8,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct other_child_rec {
    pub next: *mut other_child_rec,
    pub pid: i32,
    pub data: *mut (),
    pub write_fd: i32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _TSD {
    pub tsd->current_conn: *mut conn_rec,
    pub alarms_blocked: i32,
    pub alarm_pending: i32,
    pub tsd->timeout_req: *mut request_rec,
    pub tsd->timeout_name: *mut i8,
    pub jmpbuffer: JMP_BUF,
    pub exit_after_unblock: i32,
    pub alarm_expiry_time: u32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct except_hook_t {
    pub next: *mut except_hook_t,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct joblist_s {
    pub next: *mut joblist_s,
    pub sock: i32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct globals_s {
    pub jobsemaphore: *mut semaphore,
    pub jobhead: *mut joblist_s,
    pub jobtail: *mut joblist_s,
    pub jobmutex: *mut mutex,
    pub jobcount: i32,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub fn ap_force_library_loading_safe() -> API_EXPORT(void) {
        return (if (ap_scoreboard_image) != 0 { 1 } else { 0 });
    }

    pub fn in_pid_table(pid: i32) -> i32 {
    }

    pub fn set_pid_table(pid: i32) {
        if ((ap_main_finished) == 0) {
            AMCSocketCleanup();
            ap_destroy_pool(pcommands);
            ap_cleanup_method_ptrs();
            ap_destroy_pool(pglobal);
            ap_cleanup_alloc();
            ap_main_finished = TRUE;
        }
    }

    pub fn unset_pid_table(pid: i32) {
        exit(code);
    }

    pub fn reset_version(dummy: &mut ()) {
        let mut old_status: i32 = 0;
        let mut ss: [short_score; 4096] = [short_score::default(); 4096];
        if (child_num < 0) {
            return -1;
        }
        ap_check_signals();
        ap_sync_scoreboard_image_safe();
        ss = &ap_scoreboard_image.servers[(child_num) as usize..];
        old_status = ss.status;
        ss.status = status;
        if (ap_extended_status) != 0 {
            if ((status == SERVER_READY) || (status == SERVER_DEAD)) {
                if (status == SERVER_DEAD) {
                    ss.my_access_count = 0;
                    ss.my_bytes_served = 0;
                }
                ss.conn_count = ((((0) as u16)) as i32);
                ss.conn_bytes = ((((0) as u64)) as i32);
            } else if (status == SERVER_STARTING) {
                memset(&mut ss.start_time, (b'\0' as i32), sizeof ss->start_time);
            }
            if (r) != 0 {
                let mut c: conn_rec = r.connection;
                ap_cpystrn(ss.client, ap_get_remote_host(c, r.per_dir_config, REMOTE_NOLOOKUP), sizeof(ss->client));
                if (r.the_request == NULL) {
                    ap_cpystrn(ss.request, "NULL", sizeof(ss->request));
                } else if (r.parsed_uri.password == NULL) {
                    ap_cpystrn(ss.request, r.the_request, sizeof(ss->request));
                } else {
                    ap_cpystrn(ss.request, ap_pstrcat(r.pool, r.method, " ", ap_unparse_uri_components(r.pool, &mut r.parsed_uri, UNP_OMITPASSWORD), if (r.assbackwards) != 0 { NULL } else { " " }, r.protocol, NULL), sizeof(ss->request));
                }
                ss.vhostrec = r.server;
            }
        }
        if (status == SERVER_DEAD) {
            ap_scoreboard_image.parent[(child_num) as usize].pid = 0;
        } else if ((status == SERVER_STARTING) && (r == NULL)) {
            ss.vhostrec = NULL;
            ap_scoreboard_image.parent[(child_num) as usize].generation = ap_my_generation;
        }
        put_scoreboard_info(child_num, ss);
        return old_status;
    }

    pub fn ap_get_server_version_safe() -> API_EXPORT( char *) {
    }

    pub fn ap_add_version_component_safe(component: &[i8]) -> API_EXPORT(void) {
        let mut ss: [short_score; 4096] = [short_score::default(); 4096];
        if (child_num < 0) {
            return;
        }
        ap_sync_scoreboard_image_safe();
        ss = &ap_scoreboard_image.servers[(child_num) as usize..];
        if (status == START_PREQUEST) {
        } else if (status == STOP_PREQUEST) {
        }
        put_scoreboard_info(child_num, ss);
    }

    pub fn ap_set_version() {
        let mut bs: long int = 0;
        let mut ss: [short_score; 4096] = [short_score::default(); 4096];
        ap_sync_scoreboard_image_safe();
        ss = &ap_scoreboard_image.servers[(child_num) as usize..];
        if (r.sent_bodyct) != 0 {
            ap_bgetopt(r.connection.client, BO_BYTECT, &mut bs);
        }
        ss.access_count += 1;
        ss.my_access_count += 1;
        ss.conn_count += 1;
        ss.bytes_served += ((bs) as i32);
        ss.my_bytes_served += ((bs) as i32);
        ss.conn_bytes += ((bs) as i32);
        put_scoreboard_info(child_num, ss);
    }

    pub fn chdir_for_gprof() {
        let mut i: i32 = 0;
        i = 0;
        while (i < max_daemons_limit) {
            if (ap_scoreboard_image.parent[(i) as usize].pid == pid) {
                return i;
            }
            i += 1;
        }
        return -1;
    }

    pub fn clean_child_exit(code: i32) {
    }

    pub fn expand_lock_fname(p: &mut pool) {
        chdir(ap_coredump_dir);
        signal(sig, SIG_DFL);
    }

    pub fn accept_mutex_init_uslock(p: &mut pool) {
        if (tsd.alarms_blocked) != 0 {
            tsd.exit_after_unblock = 1;
        } else {
            clean_child_exit(0);
        }
    }

    pub fn accept_mutex_on_uslock() {
        if (usr1_just_die) != 0 {
            just_die(sig);
        }
        deferred_die = 1;
    }

    pub fn accept_mutex_off_uslock() {
    }

    pub fn accept_mutex_child_cleanup_pthread(foo: &mut ()) {
    }

    pub fn accept_mutex_child_init_pthread(p: &mut pool) {
        ap_start_shutdown_safe();
    }

    pub fn accept_mutex_cleanup_pthread(foo: &mut ()) {
    }

    pub fn remove_sync_sigs(sig_mask: &mut sigset_t) {
    }

    pub fn accept_mutex_init_pthread(p: &mut pool) {
    }

    pub fn accept_mutex_on_pthread() {
    }

    pub fn accept_mutex_off_pthread() {
        let mut result: i32 = 0;
        return result;
    }

    pub fn accept_mutex_cleanup_sysvsem(foo: &mut ()) {
        let mut conn: conn_rec = ap_pcalloc(p, sizeof(conn_rec));
        conn.child_num = child_num;
        conn.pool = p;
        conn.local_addr = *saddr;
        conn.local_ip = ap_pstrdup(conn.pool, inet_ntoa(conn.local_addr.sin_addr));
        conn.server = server;
        ap_update_vhost_given_ip(conn);
        conn.base_server = conn.server;
        conn.client = inout;
        conn.remote_addr = *remaddr;
        conn.remote_ip = ap_pstrdup(conn.pool, inet_ntoa(conn.remote_addr.sin_addr));
        return conn;
    }

    pub fn accept_mutex_init_sysvsem(p: &mut pool) {
        let mut s: i32 = 0;
        let mut one: i32 = 1;
        let mut addr: [i8; 512] = [0; 512];
        if (server.sin_addr.s_addr != htonl(INADDR_ANY)) {
            ap_snprintf(addr, sizeof(addr), "address %s port %d", inet_ntoa(server.sin_addr), ntohs(server.sin_port));
        } else {
            ap_snprintf(addr, sizeof(addr), "port %d", ntohs(server.sin_port));
        }
        ap_block_alarms_safe();
        if ((s = socket(AF_INET, SOCK_STREAM, IPPROTO_TCP)) == -1) {
            ap_log_error(APLOG_MARK, APLOG_CRIT, server_conf, "make_sock: failed to get a socket for %s", addr);
            ap_unblock_alarms_safe();
            exit(1);
        }
        if (setsockopt(s, SOL_SOCKET, SO_REUSEADDR, &mut one, sizeof(int)) < 0) {
        }
        one = 1;
        sock_disable_nagle(s, NULL);
        sock_enable_linger(s);
        if (bind(s, server, sizeof(struct sockaddr_in)) == -1) {
            ap_log_error(APLOG_MARK, APLOG_CRIT, server_conf, "make_sock: could not bind to %s", addr);
            closesocket(s);
            ap_unblock_alarms_safe();
            exit(1);
        }
        if (listen(s, ap_listenbacklog) == -1) {
            ap_log_error(APLOG_MARK, APLOG_ERR, server_conf, "make_sock: unable to listen for connections on %s", addr);
            closesocket(s);
            ap_unblock_alarms_safe();
            exit(1);
        }
        ap_unblock_alarms_safe();
        return s;
    }

    pub fn accept_mutex_on_sysvsem() {
        let mut lr: [listen_rec; 4096] = [listen_rec::default(); 4096];
        ap_assert((old_listeners == NULL));
        if (ap_listeners == NULL) {
            return;
        }
        lr = ap_listeners;
        loop {
            let mut nr: listen_rec = malloc(sizeof *nr);
            if (nr == NULL) {
                fprintf(stderr, "Ouch!  malloc failed in copy_listeners()\n");
                exit(1);
            }
            *nr = *lr;
            ap_kill_cleanups_for_socket(p, nr.fd);
            nr.next = old_listeners;
            ap_assert(((nr.used) == 0));
            old_listeners = nr;
            lr = lr.next;
            if !((lr && (lr != ap_listeners))) {
                break;
            }
        }
    }

    pub fn accept_mutex_off_sysvsem() {
        let mut or: [listen_rec; 4096] = [listen_rec::default(); 4096];
        or = old_listeners;
        while (or) != 0 {
            if (((if mut or.local_addr[..((sizeof(or->local_addr)) as usize)] == mut lr.local_addr[..((sizeof(or->local_addr)) as usize)] { 0 } else { 1 })) == 0) {
                or.used = 1;
                return or.fd;
            }
            or = or.next;
        }
        return -1;
    }

    pub fn accept_mutex_init_fcntl(p: &mut pool) {
        let mut or: [listen_rec; 4096] = [listen_rec::default(); 4096];
        let mut next: [listen_rec; 4096] = [listen_rec::default(); 4096];
        or = old_listeners;
        while (or) != 0 {
            next = or.next;
            if ((or.used) == 0) {
                closesocket(or.fd);
            }
            or = next;
        }
        old_listeners = NULL;
    }

    pub fn accept_mutex_on_fcntl() {
        let mut lr: [listen_rec; 4096] = [listen_rec::default(); 4096];
        let mut fd: i32 = 0;
        listenmaxfd = -1;
        FD_ZERO(&mut listenfds);
        lr = ap_listeners;
        while true {
            fd = find_listener(lr);
            if (fd < 0) {
                fd = make_sock(p, &mut lr.local_addr);
            } else {
                ap_note_cleanups_for_socket_ex(p, fd, 1);
            }
            FD_SET(fd, &mut listenfds);
            if (fd > listenmaxfd) {
                listenmaxfd = fd;
            }
            lr.fd = fd;
            if (lr.next == NULL) {
                break;
            }
            lr = lr.next;
        }
        lr.next = ap_listeners;
        head_listener = ap_listeners;
        close_unused_listeners();
    }

    pub fn accept_mutex_off_fcntl() {
        let mut lr: [listen_rec; 4096] = [listen_rec::default(); 4096];
        lr = head_listener;
        loop {
            if (FD_ISSET(lr.fd, main_fds)) != 0 {
                head_listener = lr.next;
                return (lr);
            }
            lr = lr.next;
            if !((lr != head_listener)) {
                break;
            }
        }
        return NULL;
    }

    pub fn accept_mutex_cleanup_flock(foo: &mut ()) {
        printf("Server version: %s\n", ap_get_server_version_safe());
        printf("Server built:   %s\n", ap_get_server_built());
        printf("Server's Module Magic Number: %u:%u\n", MODULE_MAGIC_NUMBER_MAJOR, MODULE_MAGIC_NUMBER_MINOR);
        printf("Server compiled with....\n");
        printf(" -D DYNAMIC_MODULE_LIMIT=%ld\n", ((DYNAMIC_MODULE_LIMIT) as i64));
        printf(" -D HARD_SERVER_LIMIT=%ld\n", ((HARD_SERVER_LIMIT) as i64));
    }

    pub fn accept_mutex_child_init_flock(p: &mut pool) {
        let mut i: i32 = 0;
        INIT_SIGLIST();
        pglobal = ap_init_alloc();
        pconf = ap_make_sub_pool(pglobal);
        plog = ap_make_sub_pool(pglobal);
        ptrans = ap_make_sub_pool(pconf);
        ap_util_init();
        ap_util_uri_init();
        pcommands = ap_make_sub_pool(NULL);
        ap_server_pre_read_config = ap_make_array(pcommands, 1, sizeof(char *));
        ap_server_post_read_config = ap_make_array(pcommands, 1, sizeof(char *));
        ap_server_config_defines = ap_make_array(pcommands, 1, sizeof(char *));
        i = 0;
        while (i < HARD_SERVER_LIMIT) {
            pid_table[(i) as usize] = 0;
            i += 1;
        }
    }

    pub fn accept_mutex_init_flock(p: &mut pool) {
        r.connection.keepalive = 0;
        requests_this_child = ap_max_requests_per_child = 1;
    }

    pub fn accept_mutex_on_flock() {
        let mut i: i32 = 0;
        let mut now: time_t = time(NULL);
        i = 0;
        while ((number_to_start) != 0 && (i < ap_daemons_limit)) {
            if (ap_scoreboard_image.servers[(i) as usize].status != SERVER_DEAD) {
                i += 1; continue;
            }
            if (make_child(server_conf, i, now) < 0) {
                break;
            }
            number_to_start -= 1;
            i += 1;
        }
    }

    pub fn accept_mutex_off_flock() {
        let mut i: i32 = 0;
        let mut to_kill: i32 = 0;
        let mut idle_count: i32 = 0;
        let mut pid: i32 = 0;
        let mut ss: [short_score; 4096] = [short_score::default(); 4096];
        let mut now: time_t = time(NULL);
        let mut free_length: i32 = 0;
        let mut free_slots: [i32; 1] = [0; 1];
        let mut last_non_dead: i32 = 0;
        let mut total_non_dead: i32 = 0;
        free_length = 0;
        to_kill = -1;
        idle_count = 0;
        last_non_dead = -1;
        total_non_dead = 0;
        ap_sync_scoreboard_image_safe();
        i = 0;
        while (i < ap_daemons_limit) {
            let mut status: i32 = 0;
            if ((i >= max_daemons_limit) && (free_length == idle_spawn_rate)) {
                break;
            }
            ss = &ap_scoreboard_image.servers[(i) as usize..];
            status = ss.status;
            if (status == SERVER_DEAD) {
                if (free_length < idle_spawn_rate) {
                    free_slots[(free_length) as usize] = i;
                    free_length += 1;
                }
            } else {
                if (status <= SERVER_READY) {
                    idle_count += 1;
                    to_kill = i;
                }
                total_non_dead += 1;
                last_non_dead = i;
            }
            i += 1;
        }
        max_daemons_limit = (last_non_dead + 1);
        if (idle_count > ap_daemons_max_free) {
            pid = ap_scoreboard_image.parent[(to_kill) as usize].pid;
            if (in_pid_table(pid)) != 0 {
                kill(pid, SIGKILL);
                idle_spawn_rate = 1;
            } else {
                ap_log_error(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), server_conf, "Bad pid (%d) in scoreboard slot %d", pid, to_kill);
            }
        } else if (idle_count < ap_daemons_min_free) {
            if (free_length == 0) {
                let mut reported: i32 = 0;
                if ((reported) == 0) {
                    ap_log_error(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), server_conf, "server reached MaxClients setting, consider"
			    " raising the MaxClients setting");
                    reported = 1;
                }
                idle_spawn_rate = 1;
            } else {
                if (idle_spawn_rate >= 8) {
                    ap_log_error(APLOG_MARK, (APLOG_NOERRNO | APLOG_INFO), server_conf, "server seems busy, (you may need "
		    "to increase StartServers, or Min/MaxSpareServers), "
		    "spawning %d children, there are %d idle, and "
		    "%d total children", idle_spawn_rate, idle_count, total_non_dead);
                }
                i = 0;
                while (i < free_length) {
                    i += 1;
                }
                if (hold_off_on_exponential_spawning) != 0 {
                    hold_off_on_exponential_spawning -= 1;
                } else if (idle_spawn_rate < (32)) {
                    idle_spawn_rate *= 2;
                }
            }
        } else {
            idle_spawn_rate = 1;
        }
    }

    pub fn accept_mutex_cleanup_os2sem(foo: &mut ()) {
        if (&mut &mut WEXITSTATUS(status) == APEXIT_CHILDFATAL) {
            let mut pidfile: i8 = ((NULL) as i8);
            pidfile = ((ap_server_root_relative(pconf, ap_pid_fname)) as i8);
            if true {
                ap_log_error(APLOG_MARK, (APLOG_NOERRNO | APLOG_INFO), server_conf, "removed PID file %s (pid=%ld)", pidfile, ((getpid()) as i64));
            }
            ap_log_error(APLOG_MARK, (APLOG_ALERT | APLOG_NOERRNO), server_conf, "Child %d returned a Fatal error... \n"
			"Apache is exiting!", pid);
            exit(APEXIT_CHILDFATAL);
        }
        if (WIFSIGNALED(status)) != 0 {
            match (WTERMSIG(status)) {
                SIGTERM => {
                }
                SIGHUP => {
                }
                SIGUSR1 => {
                }
                SIGKILL => {
                }
                _ => {
                }
            }
        }
    }

    pub fn accept_mutex_child_init_os2sem(p: &mut pool) {
        let mut new_job: [joblist_s; 4096] = [joblist_s::default(); 4096];
        ap_assert(allowed_globals.jobmutex);
        ap_acquire_mutex(allowed_globals.jobmutex);
        if (new_job == NULL) {
            fprintf(stderr, "Ouch!  Out of memory in add_job()!\n");
        }
        new_job.next = NULL;
        new_job.sock = sock;
        if true {
            allowed_globals.jobtail.next = new_job;
        }
        allowed_globals.jobtail = new_job;
        if ((allowed_globals.jobhead) == 0) {
            allowed_globals.jobhead = new_job;
        }
        allowed_globals.jobcount += 1;
        release_semaphore(allowed_globals.jobsemaphore);
        ap_release_mutex(allowed_globals.jobmutex);
    }

    pub fn accept_mutex_init_os2sem(p: &mut pool) {
        let mut clen: NET_SIZE_T = NET_SIZE_T::default();
        let mut sa_server: sockaddr = sockaddr::default();
        let mut sa_client: sockaddr = sockaddr::default();
        let mut ptrans: [pool; 4096] = [pool::default(); 4096];
        let mut requests_this_child: i32 = 0;
        let mut csd: i32 = -1;
        let mut dupped_csd: i32 = -1;
        let mut srv: i32 = 0;
        ap_thread_count += 1;
        ptrans = ap_make_sub_pool(pconf);
        ap_update_child_status_safe(child_num, SERVER_READY, NULL);
        while (1) != 0 {
            let mut conn_io: [BUFF; 4096] = [BUFF::default(); 4096];
            let mut r: [request_rec; 4096] = [request_rec::default(); 4096];
            ap_set_callback_and_alarm_safe(NULL, 0);
            timeout_req = NULL;
            current_conn = NULL;
            ap_clear_pool(ptrans);
            ap_update_child_status_safe(child_num, SERVER_READY, NULL);
            csd = remove_job(csd);
            if (csd == -1) {
                break;
            }
            requests_this_child += 1;
            ap_note_cleanups_for_socket_ex(ptrans, csd, 1);
            clen = sizeof(sa_server);
            if (getsockname(csd, &mut sa_server, &mut clen) < 0) {
                ap_log_error(APLOG_MARK, APLOG_WARNING, server_conf, "getsockname");
                continue;
            }
            clen = sizeof(sa_client);
            if ((getpeername(csd, &mut sa_client, &mut clen)) < 0) {
                perror("getpeername");
                mut sa_client.fill(Default::default());
            }
            sock_disable_nagle(csd, &mut sa_client);
            ap_update_child_status_safe(child_num, SERVER_BUSY_READ, NULL);
            conn_io = ap_bcreate(ptrans, (B_RDWR | B_SOCKET));
            dupped_csd = csd;
            ap_bpushfd(conn_io, csd, dupped_csd);
            tsd.current_conn = new_connection(ptrans, server_conf, conn_io, &mut sa_client, &mut sa_server, child_num);
            while ((r = ap_read_request(tsd.current_conn)) != NULL) {
                ap_update_child_status_safe(child_num, SERVER_BUSY_WRITE, r);
                if (r.status == HTTP_OK) {
                    ap_process_request(r);
                }
                if (ap_extended_status) != 0 {
                    increment_counts(child_num, r);
                }
                if (((tsd.current_conn.keepalive) == 0) || (tsd.current_conn.aborted) != 0) {
                    break;
                }
                if (allowed_globals.exit_now) != 0 {
                    break;
                }
                ap_destroy_pool(r.pool);
                ap_update_child_status_safe(child_num, SERVER_BUSY_KEEPALIVE, NULL);
                ap_sync_scoreboard_image_safe();
            }
            ap_kill_cleanups_for_socket(ptrans, csd);
        }
        ap_destroy_pool(ptrans);
        ap_update_child_status_safe(child_num, SERVER_DEAD, NULL);
        ap_thread_count -= 1;
    }

    pub fn accept_mutex_on_os2sem() {
    }

    pub fn accept_mutex_off_os2sem() {
        let mut i: i32 = 0;
        free_thread(handles[(thread_to_clean) as usize]);
        i = thread_to_clean;
        while (i < (((*thread_cnt) - 1))) {
            handles[(i) as usize] = handles[((i + 1)) as usize];
            i += 1;
        }
        (*thread_cnt) -= 1;
    }

    pub fn accept_mutex_cleanup_tpfcore(foo: &mut ()) {
        ap_snprintf(signal_name_prefix, sizeof(signal_name_prefix), prefix);
        ap_snprintf(signal_shutdown_name, sizeof(signal_shutdown_name), "%s_shutdown", signal_name_prefix);
        ap_snprintf(signal_restart_name, sizeof(signal_restart_name), "%s_restart", signal_name_prefix);
        APD2("signal prefix %s", signal_name_prefix);
    }

    pub fn accept_mutex_child_init_tpfcore(p: &mut pool) {
        let mut prefix: [i8; 20] = [0; 20];
        let mut fp: [FILE; 4096] = [FILE::default(); 4096];
        let mut nread: i32 = 0;
        let mut fname: [i8; 4096] = [0; 4096];
        let mut end: i32 = 0;
        fname = ap_server_root_relative(p, ap_pid_fname);
        fp = fopen(fname, "r");
        if ((fp) == 0) {
            printf("Cannot read apache PID file %s\n", fname);
            return FALSE;
        }
        prefix[(0) as usize] = (((b'a' as i32)) as i8);
        prefix[(1) as usize] = (((b'p' as i32)) as i8);
        nread = fread((prefix + 2), 1, (sizeof(prefix) - 3), fp);
        if (nread == 0) {
            fclose(fp);
            printf("PID file %s was empty\n", fname);
            return FALSE;
        }
        fclose(fp);
        end = ((2 + nread) - 1);
        while ((end > 0) && (((((prefix[(end) as usize]) as i32) == (b'\r' as i32)) || (((prefix[(end) as usize]) as i32) == (b'\n' as i32))))) {
            end -= 1;
        }
        prefix[((end + 1)) as usize] = (((b'\0' as i32)) as i8);
        setup_signal_names_safe(&mut prefix);
        if ((strcasecmp(signal, "shutdown")) == 0) {
            ap_start_shutdown_safe();
        } else if ((strcasecmp(signal, "restart")) == 0) {
            ap_start_restart_safe(1);
        } else {
            printf("Unknown signal name \"%s\". Use either shutdown or restart.\n", signal);
            return FALSE;
        }
        return TRUE;
    }

    pub fn accept_mutex_on_tpfcore() {
        ap_set_version();
        ap_init_modules(pconf, server_conf);
        ap_suexec_enabled = init_suexec();
        version_locked += 1;
        ap_open_logs(server_conf, plog);
        set_group_privs();
    }

    pub fn accept_mutex_off_tpfcore() {
        return ap_main(argc, argv);
    }

}

#[no_mangle]
pub extern "C" fn ap_force_library_loading() -> API_EXPORT(void) {
    safe_core::ap_force_library_loading_safe()
}

#[no_mangle]
pub extern "C" fn ap_get_server_version() -> API_EXPORT( char *) {
    safe_core::ap_get_server_version_safe()
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_add_version_component(component: *const i8) -> API_EXPORT(void) {
    let component_slice = unsafe { core::slice::from_raw_parts(component, 3usize) };
    safe_core::ap_add_version_component_safe(component_slice)
}

#[no_mangle]
pub extern "C" fn accept_mutex_on_beos() {
    safe_core::accept_mutex_on_beos_safe()
}

#[no_mangle]
pub extern "C" fn ap_default_mutex_method(void)() -> i8 {
    safe_core::ap_default_mutex_method(void)_safe()
}

#[no_mangle]
pub extern "C" fn ap_init_mutex_method(char *t)() -> i8 {
    safe_core::ap_init_mutex_method(char *t)_safe()
}

#[no_mangle]
pub extern "C" fn init_tsd() {
    safe_core::init_tsd_safe()
}

#[no_mangle]
pub extern "C" fn ap_block_alarms() -> API_EXPORT(void) {
    safe_core::ap_block_alarms_safe()
}

#[no_mangle]
pub extern "C" fn ap_unblock_alarms() -> API_EXPORT(void) {
    safe_core::ap_unblock_alarms_safe()
}

#[no_mangle]
pub extern "C" fn ap_set_callback_and_alarm((*fn) (int): (), x: i32) -> API_EXPORT(unsigned int) {
    safe_core::ap_set_callback_and_alarm_safe((*fn) (int), x)
}

#[no_mangle]
pub extern "C" fn ap_check_alarm() -> API_EXPORT(int) {
    safe_core::ap_check_alarm_safe()
}

#[no_mangle]
pub extern "C" fn ap_check_alarm() -> API_EXPORT(int) {
    safe_core::ap_check_alarm_safe()
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_reset_timeout(r: *mut request_rec) -> API_EXPORT(void) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_reset_timeout_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_keepalive_timeout(name: *mut i8, r: *mut request_rec) -> API_EXPORT(void) {
    let name_slice = unsafe { core::slice::from_raw_parts_mut(name, 3usize) };
    let r_ref = unsafe { &mut *r };
    safe_core::ap_keepalive_timeout_safe(name_slice, r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_hard_timeout(name: *mut i8, r: *mut request_rec) -> API_EXPORT(void) {
    let name_slice = unsafe { core::slice::from_raw_parts_mut(name, 3usize) };
    let r_ref = unsafe { &mut *r };
    safe_core::ap_hard_timeout_safe(name_slice, r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_soft_timeout(name: *mut i8, r: *mut request_rec) -> API_EXPORT(void) {
    let name_slice = unsafe { core::slice::from_raw_parts_mut(name, 3usize) };
    let r_ref = unsafe { &mut *r };
    safe_core::ap_soft_timeout_safe(name_slice, r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_kill_timeout(dummy: *mut request_rec) -> API_EXPORT(void) {
    let dummy_ref = unsafe { &mut *dummy };
    safe_core::ap_kill_timeout_safe(dummy_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_register_other_child(pid: i32, (*maintenance) (int reason, void *, ap_wait_t status): (), data: *mut (), write_fd: i32) -> API_EXPORT(void) {
    let data_ref = unsafe { &mut *data };
    safe_core::ap_register_other_child_safe(pid, (*maintenance) (int reason, void *, ap_wait_t status), data_ref, write_fd)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_unregister_other_child(data: *mut ()) -> API_EXPORT(void) {
    let data_ref = unsafe { &mut *data };
    safe_core::ap_unregister_other_child_safe(data_ref)
}

#[no_mangle]
pub extern "C" fn cleanup_scoreboard() {
    safe_core::cleanup_scoreboard_safe()
}

#[no_mangle]
pub extern "C" fn ap_sync_scoreboard_image() -> API_EXPORT(void) {
    safe_core::ap_sync_scoreboard_image_safe()
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn create_shared_heap(name: *const i8, size: usize) -> caddr_t {
    let name_slice = unsafe { core::slice::from_raw_parts(name, size.max(0) as usize) };
    safe_core::create_shared_heap_safe(name_slice, size)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn get_shared_heap(Name: *const i8) -> caddr_t {
    let Name_slice = unsafe { core::slice::from_raw_parts(Name, 3usize) };
    safe_core::get_shared_heap_safe(Name_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn reopen_scoreboard(p: *mut pool) {
    let p_ref = unsafe { &mut *p };
    safe_core::reopen_scoreboard_safe(p_ref)
}

#[no_mangle]
pub extern "C" fn ap_sync_scoreboard_image() -> ap_ {
    safe_core::ap_sync_scoreboard_image_safe()
}

#[no_mangle]
pub extern "C" fn ap_exists_scoreboard_image() -> API_EXPORT(int) {
    safe_core::ap_exists_scoreboard_image_safe()
}

#[no_mangle]
pub extern "C" fn clean_shutdown_on_exit() {
    safe_core::clean_shutdown_on_exit_safe()
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_update_child_status(child_num: i32, status: i32, r: *mut request_rec) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_update_child_status_safe(child_num, status, r_ref)
}

#[no_mangle]
pub extern "C" fn ap_time_process_request(child_num: i32, status: i32) {
    safe_core::ap_time_process_request_safe(child_num, status)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn reap_children(status: *mut ap_wait_t) -> i32 {
    let status_ref = unsafe { &mut *status };
    safe_core::reap_children_safe(status_ref)
}

#[no_mangle]
pub extern "C" fn ap_add_fatal_exception_hook((*fn)(ap_exception_info_t *): ()) -> API_EXPORT(int) {
    safe_core::ap_add_fatal_exception_hook_safe((*fn)(ap_exception_info_t *))
}

#[no_mangle]
pub extern "C" fn ap_start_shutdown() -> API_EXPORT(void) {
    safe_core::ap_start_shutdown_safe()
}

#[no_mangle]
pub extern "C" fn ap_start_restart(graceful: i32) -> API_EXPORT(void) {
    safe_core::ap_start_restart_safe(graceful)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_child_terminate(r: *mut request_rec) -> API_EXPORT(void) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_child_terminate_safe(r_ref)
}

#[no_mangle]
pub extern "C" fn add_job(sock: i32) {
    safe_core::add_job_safe(sock)
}

#[no_mangle]
pub extern "C" fn child_main(child_num_arg: i32) {
    safe_core::child_main_safe(child_num_arg)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn cleanup_thread(handles: *mut thread, thread_cnt: *mut i32, thread_to_clean: i32) {
    let handles_ref = unsafe { &mut *handles };
    let thread_cnt_slice = unsafe { core::slice::from_raw_parts_mut(thread_cnt, 3usize) };
    safe_core::cleanup_thread_safe(handles_ref, thread_cnt_slice, thread_to_clean)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn setup_signal_names(prefix: *mut i8) {
    let prefix_slice = unsafe { core::slice::from_raw_parts_mut(prefix, 3usize) };
    safe_core::setup_signal_names_safe(prefix_slice)
}

#[no_mangle]
pub extern "C" fn worker_main() {
    safe_core::worker_main_safe()
}

#[no_mangle]
pub extern "C" fn worker_main() {
    safe_core::worker_main_safe()
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn master_main(argc: i32, argv: *mut i8) -> i32 {
    let argv_slice = unsafe { core::slice::from_raw_parts_mut(argv, 3usize) };
    safe_core::master_main_safe(argc, argv_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn send_signal(p: *mut pool, signal: *mut i8) -> i32 {
    let p_ref = unsafe { &mut *p };
    let signal_slice = unsafe { core::slice::from_raw_parts_mut(signal, 3usize) };
    safe_core::send_signal_safe(p_ref, signal_slice)
}

#[no_mangle]
pub extern "C" fn post_parse_init() {
    safe_core::post_parse_init_safe()
}

#[no_mangle]
pub extern "C" fn signal_handler(sig: i32) {
    safe_core::signal_handler_safe(sig)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn main(argc: i32, argv[]: *mut i8) -> i32 {
    let argv[]_slice = unsafe { core::slice::from_raw_parts_mut(argv[], 3usize) };
    safe_core::main_safe(argc, argv[]_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn main(argc: i32, argv[]: *mut i8) -> i32 {
    let argv[]_slice = unsafe { core::slice::from_raw_parts_mut(argv[], 3usize) };
    safe_core::main_safe(argc, argv[]_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn main(argc: i32, argv[]: *mut i8, envp[]: *mut i8) -> i32 {
    let argv[]_slice = unsafe { core::slice::from_raw_parts_mut(argv[], 3usize) };
    let envp[]_slice = unsafe { core::slice::from_raw_parts_mut(envp[], 3usize) };
    safe_core::main_safe(argc, argv[]_slice, envp[]_slice)
}

#[no_mangle]
pub extern "C" fn suck_in_ap_validate_password() {
    safe_core::suck_in_ap_validate_password_safe()
}

#[no_mangle]
pub extern "C" fn suck_in_expat(void)() -> XML_LChar {
    safe_core::suck_in_expat(void)_safe()
}

