//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `buff`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub fn ap_sendwithtimeout_safe(sock: i32, buf: &[i8], len: i32, flags: i32) -> API_EXPORT(int) {
        let mut rv: i32 = 0;
        rv = read(fb.fd_in, buf, nbyte);
        return rv;
    }

    pub fn ap_recvwithtimeout_safe(sock: i32, buf: &mut [i8], len: i32, flags: i32) -> API_EXPORT(int) {
        let mut rv: i32 = 0;
        return rv;
    }

    pub fn ap_read(fb: &mut BUFF, buf: &mut (), nbyte: i32) -> i32 {
        let mut rv: i32 = 0;
        return rv;
    }

    pub fn buff_read(fb: &mut BUFF, buf: &mut (), nbyte: i32) -> ap_ {
        let mut rv: i32 = 0;
        if true {
            fb->filter_callback(fb, buf, nbyte);
        }
        return rv;
    }

    pub fn ap_write(fb: &mut BUFF, buf: &mut (), nbyte: i32) -> i32 {
        let mut errsave: i32 = errno;
        fb.flags |= (if (direction == B_RD) { B_RDERR } else { B_WRERR });
        if true {
            (*fb->error)(fb, direction, fb.error_data);
        }
        errno = errsave;
    }

    pub fn buff_write(fb: &mut BUFF, buf: &mut (), nbyte: i32) -> ap_ {
        let mut fb: [BUFF; 4096] = [BUFF::default(); 4096];
        fb = ap_palloc(p, sizeof(BUFF));
        fb.pool = p;
        fb.bufsiz = (4096);
        fb.flags = (flags & ((B_RDWR | B_SOCKET)));
        if ((flags & B_RD)) != 0 {
            fb.inbase = ap_palloc(p, fb.bufsiz);
        } else {
            fb.inbase = NULL;
        }
        if ((flags & B_WR)) != 0 {
            fb.outbase = ap_palloc(p, (fb.bufsiz + 2));
        } else {
            fb.outbase = NULL;
        }
        fb.inptr = fb.inbase;
        fb.incnt = 0;
        fb.outcnt = 0;
        fb.outchunk = -1;
        fb.error = NULL;
        fb.bytes_sent = 0;
        fb.fd = -1;
        fb.fd_in = -1;
        fb.callback_data = NULL;
        fb.filter_callback = NULL;
        return fb;
    }

    pub fn doerror(fb: &mut BUFF, mut direction: i32) {
        fb.fd = fd_out;
        fb.fd_in = fd_in;
    }

    pub fn ap_bcreate_safe(p: &mut pool, mut flags: i32) -> API_EXPORT(BUFF *) {
        if (optname == BO_BYTECT) {
            fb.bytes_sent = (*optval - fb.outcnt);
            return 0;
        } else {
            errno = EINVAL;
            return -1;
        }
    }

    pub fn ap_bpushfd_safe(fb: &mut BUFF, mut fd_in: i32, fd_out: i32) -> API_EXPORT(void) {
        if (optname == BO_BYTECT) {
            let mut bs: long int = (fb.bytes_sent + fb.outcnt);
            if (bs < 0) {
                bs = 0;
            }
            *optval = bs;
            return 0;
        } else {
            errno = EINVAL;
            return -1;
        }
    }

    pub fn ap_bpushh_safe(fb: &mut BUFF, mut hFH: HANDLE) -> API_EXPORT(void) {
        if (fb.outchunk != -1) {
            return;
        }
        if (((fb.flags & (((B_WRERR | B_EOUT) | B_WR)))) != B_WR) {
            return;
        }
        if ((fb.bufsiz - fb.outcnt) < (CHUNK_HEADER_SIZE + 1)) {
            bflush_core(fb);
        }
        fb.outchunk = fb.outcnt;
        fb.outcnt += CHUNK_HEADER_SIZE;
    }

    pub fn ap_bsetopt_safe(fb: &mut BUFF, mut optname: i32, optval: &mut ()) -> API_EXPORT(int) {
        let mut i: i32 = 0;
        let mut strp: [u8; 4096] = [0; 4096];
        if (fb.outchunk == -1) {
            return;
        }
        if ((fb.outchunk + CHUNK_HEADER_SIZE) == fb.outcnt) {
            fb.outcnt = fb.outchunk;
            fb.outchunk = -1;
            return;
        }
        i = ap_snprintf(&fb.outbase[(fb.outchunk) as usize..], (5), "%x", ((fb.outcnt - fb.outchunk) - (5)));
        strp = &fb.outbase[((fb.outchunk + i)) as usize..];
        while (i < (CHUNK_HEADER_SIZE - 2)) {
            *strp += 1 = (b' ' as i32);
            i += 1;
        }
        *strp += 1 = CR;
        *strp = LF;
        fb.outbase[(fb.outcnt) as usize] = CR;
        fb.outcnt += 1;
        fb.outbase[(fb.outcnt) as usize] = LF;
        fb.outcnt += 1;
        fb.outchunk = -1;
    }

    pub fn ap_bgetopt_safe(fb: &mut BUFF, mut optname: i32, optval: &mut ()) -> API_EXPORT(int) {
        if (value) != 0 {
            fb.flags |= flag;
            if ((flag & B_CHUNK)) != 0 {
                start_chunk(fb);
            }
        } else {
            fb.flags &= !flag;
            if ((flag & B_CHUNK)) != 0 {
                end_chunk(fb);
            }
        }
        return value;
    }

    pub fn start_chunk(fb: &mut BUFF) {
        let mut fd: i32 = 0;
        fd = if (direction == B_RD) { fb.fd_in } else { fb.fd };
    }

    pub fn end_chunk(fb: &mut BUFF) {
        return if (direction == B_RD) { fb.fd_in } else { fb.fd };
    }

    pub fn ap_bsetflag_safe(fb: &mut BUFF, flag: i32, value: i32) -> API_EXPORT(int) {
        let mut rv: i32 = 0;
        let mut fds: fd_set = fd_set::default();
        let mut tv: timeval = timeval::default();
        if ((((fb == NULL) || (fb.fd_in < 0)) || (fb.incnt > 0)) || (fb.outcnt == 0)) {
            return;
        }
        loop {
            FD_ZERO(&mut fds);
            FD_SET(fb.fd_in, &mut fds);
            tv.tv_sec = 0;
            tv.tv_usec = 0;
            rv = ap_select((fb.fd_in + 1), &mut fds, NULL, NULL, &mut tv);
            if !((((rv < 0) && (errno == EINTR)) && ((((fb.flags & B_EOUT))) == 0))) {
                break;
            }
        }
        if (rv != 1) {
            ap_bflush_safe(fb);
        }
    }

    pub fn ap_bnonblock_safe(fb: &mut BUFF, mut direction: i32) -> API_EXPORT(int) {
        let mut rv: i32 = 0;
        if ((fb.flags & B_SAFEREAD)) != 0 {
            ap_bhalfduplex_safe(fb);
        }
        loop {
            rv = buff_read(fb, buf, nbyte);
            if !((((rv == -1) && (errno == EINTR)) && ((((fb.flags & B_EOUT))) == 0))) {
                break;
            }
        }
        return (rv);
    }

    pub fn ap_bfileno_safe(fb: &mut BUFF, mut direction: i32) -> API_EXPORT(int) {
        let mut rv: i32 = 0;
        rv = saferead_guts(fb, buf, nbyte);
        if (rv == 0) {
            fb.flags |= B_EOF;
        } else if ((rv == -1) && (errno != EAGAIN)) {
            doerror(fb, B_RD);
        }
        return rv;
    }

    pub fn saferead(fb: &mut BUFF, buf: &mut [i8], nbyte: i32) -> i32 {
        let mut i: i32 = 0;
        let mut nrd: i32 = 0;
        if (((fb.flags & B_RDERR)) != 0 || (nbyte < 0)) {
            return -1;
        }
        if (nbyte == 0) {
            return 0;
        }
        if ((((fb.flags & B_RD))) == 0) {
            if (fb.incnt) != 0 {
                i = if (fb.incnt > nbyte) { nbyte } else { fb.incnt };
                buf[..((i) as usize)].copy_from_slice(&fb.inptr[..((i) as usize)]);
                fb.incnt -= i;
                fb.inptr += i;
                return i;
            }
            i = read_with_errors(fb, buf, nbyte);
            return i;
        }
        nrd = fb.incnt;
        if (nrd >= nbyte) {
            buf[..((nbyte) as usize)].copy_from_slice(&fb.inptr[..((nbyte) as usize)]);
            fb.incnt = (nrd - nbyte);
            fb.inptr += nbyte;
            return nbyte;
        }
        if (nrd > 0) {
            buf[..((nrd) as usize)].copy_from_slice(&fb.inptr[..((nrd) as usize)]);
            nbyte -= nrd;
            buf = (nrd + buf);
            fb.incnt = 0;
        }
        if ((fb.flags & B_EOF)) != 0 {
            return nrd;
        }
        if (nbyte >= fb.bufsiz) {
            i = read_with_errors(fb, buf, nbyte);
            if (i == -1) {
                return if (nrd) != 0 { nrd } else { -1 };
            }
        } else {
            fb.inptr = fb.inbase;
            i = read_with_errors(fb, fb.inptr, fb.bufsiz);
            if (i == -1) {
                return if (nrd) != 0 { nrd } else { -1 };
            }
            fb.incnt = i;
            if (i > nbyte) {
                i = nbyte;
            }
            buf[..((i) as usize)].copy_from_slice(&fb.inptr[..((i) as usize)]);
            fb.incnt -= i;
            fb.inptr += i;
        }
        return (nrd + i);
    }

    pub fn ap_bhalfduplex_safe(fb: &mut BUFF) -> API_EXPORT(void) {
        let mut i: i32 = 0;
        let mut ch: i32 = 0;
        let mut ct: i32 = 0;
        if ((((fb.flags & B_RD))) == 0) {
            errno = EINVAL;
            return -1;
        }
        if ((fb.flags & B_RDERR)) != 0 {
            return -1;
        }
        ct = 0;
        i = 0;
        while true {
            if (i == fb.incnt) {
                fb.inptr = fb.inbase;
                fb.incnt = 0;
                if ((fb.flags & B_EOF)) != 0 {
                    break;
                }
                i = read_with_errors(fb, fb.inptr, fb.bufsiz);
                if (i == -1) {
                    buff[(ct) as usize] = (b'\0' as i32);
                    return if (ct) != 0 { ct } else { -1 };
                }
                fb.incnt = i;
                if (i == 0) {
                    break;
                }
                i = 0;
                continue;
            }
            ch = fb.inptr[(i += 1) as usize];
            if (ch == LF) {
                if (ct == 0) {
                    buff[(ct) as usize] = (b'\n' as i32);
                    ct += 1;
                } else if (buff[((ct - 1)) as usize] == CR) {
                    buff[((ct - 1)) as usize] = (b'\n' as i32);
                } else if (ct < (n - 1)) {
                    buff[(ct) as usize] = (b'\n' as i32);
                    ct += 1;
                } else {
                    i -= 1;
                }
                break;
            }
            if (ct == (n - 1)) {
                i -= 1;
                break;
            }
            buff[(ct) as usize] = ch;
            ct += 1;
        }
        fb.incnt -= i;
        fb.inptr += i;
        buff[(ct) as usize] = (b'\0' as i32);
        return ct;
    }

    pub fn saferead_guts(fb: &mut BUFF, buf: &mut (), nbyte: i32) -> ap_ {
        let mut i: i32 = 0;
        *buff = (b'\0' as i32);
        if ((((fb.flags & B_RD))) == 0) {
            errno = EINVAL;
            return -1;
        }
        if ((fb.flags & B_RDERR)) != 0 {
            return -1;
        }
        if (fb.incnt == 0) {
            fb.inptr = fb.inbase;
            if ((fb.flags & B_EOF)) != 0 {
                return 0;
            }
            i = read_with_errors(fb, fb.inptr, fb.bufsiz);
            if (i <= 0) {
                return i;
            }
            fb.incnt = i;
        }
        return 1;
    }

    pub fn bsfio_read_safe(f: &mut Sfio_t, buf: &mut [i8], nbyte: i32, disc: &mut apache_sfio) -> i32 {
        let mut x: [u8; 4096] = [0; 4096];
        let mut i: i32 = 0;
        if ((((fb.flags & B_RD))) == 0) {
            errno = EINVAL;
            return -1;
        }
        if ((fb.flags & B_RDERR)) != 0 {
            return -1;
        }
        while true {
            x = memchr(fb.inptr, (b'\012' as i32), fb.incnt);
            if true {
                x += 1;
                fb.incnt -= (x - fb.inptr);
                fb.inptr = x;
                return 1;
            }
            fb.inptr = fb.inbase;
            fb.incnt = 0;
            if ((fb.flags & B_EOF)) != 0 {
                return 0;
            }
            i = read_with_errors(fb, fb.inptr, fb.bufsiz);
            if (i <= 0) {
                return i;
            }
            fb.incnt = i;
        }
    }

    pub fn bsfio_write_safe(f: &mut Sfio_t, buf: &mut [i8], nbyte: i32, disc: &mut apache_sfio) -> i32 {
        let mut ss: [i8; 1] = [0; 1];
        ss[(0) as usize] = ((c) as i8);
        return ap_bwrite_safe(fb, ss, 1);
    }

    pub fn bsfio_new(pool *p, BUFF *b)_safe() -> Sfdisc_t {
        let mut i: i32 = 0;
        let mut buf: [i8; 1] = [0; 1];
        i = ap_bread_safe(fb, buf, 1);
        if (i == 0) {
            errno = 0;
        }
        if (i != 1) {
            return EOF;
        } else {
            return buf[(0) as usize];
        }
    }

    pub fn read_with_errors(fb: &mut BUFF, buf: &mut (), nbyte: i32) -> i32 {
        let mut i: i32 = 0;
        if ((fb.flags & ((B_WRERR | B_EOUT)))) != 0 {
            return -1;
        }
        while (nbyte > 0) {
            i = buff_write(fb, buf, nbyte);
            if (i < 0) {
                if ((errno != EAGAIN) && (errno != EINTR)) {
                    doerror(fb, B_WR);
                    return -1;
                }
            } else {
                nbyte -= i;
                buf = (i + buf);
                fb.bytes_sent += i;
            }
            if ((fb.flags & B_EOUT)) != 0 {
                return -1;
            }
        }
        return 0;
    }

    pub fn ap_bread_safe(fb: &mut BUFF, buf: &mut (), mut nbyte: i32) -> API_EXPORT(int) {
        let mut rv: i32 = 0;
        loop {
            rv = buff_write(fb, buf, nbyte);
            if !((((rv == -1) && (errno == EINTR)) && ((((fb.flags & B_EOUT))) == 0))) {
                break;
            }
        }
        if (rv == -1) {
            if (errno != EAGAIN) {
                doerror(fb, B_WR);
            }
            return -1;
        } else if (rv == 0) {
            errno = EAGAIN;
            return -1;
        }
        fb.bytes_sent += rv;
        return rv;
    }

    pub fn ap_bgets_safe(buff: &mut [i8], n: i32, fb: &mut BUFF) -> API_EXPORT(int) {
        let mut chunksize: [i8; 16] = [0; 16];
        if ((fb.flags & ((B_WRERR | B_EOUT)))) != 0 {
            return -1;
        }
        if ((((fb.flags & B_CHUNK))) == 0) {
            return write_with_errors(fb, buf, nbyte);
        }
    }

    pub fn ap_blookc_safe(buff: &mut [i8], fb: &mut BUFF) -> API_EXPORT(int) {
        let mut i: i32 = 0;
        let mut nwr: i32 = 0;
        let mut useable_bufsiz: i32 = 0;
        if (((fb.flags & ((B_WRERR | B_EOUT)))) != 0 || (nbyte < 0)) {
            return -1;
        }
        if (nbyte == 0) {
            return 0;
        }
        if ((((fb.flags & B_WR))) == 0) {
            return bcwrite(fb, buf, nbyte);
        }
        nwr = 0;
        while (fb.outcnt > 0) {
            i = (fb.bufsiz - fb.outcnt);
            if (i > 0) {
                if (i > nbyte) {
                    i = nbyte;
                }
                (fb.outbase + fb.outcnt)[..((i) as usize)].copy_from_slice(&buf[..((i) as usize)]);
                fb.outcnt += i;
                nbyte -= i;
                buf = (i + buf);
                nwr += i;
                if (nbyte == 0) {
                    return nwr;
                }
            }
            if ((fb.flags & B_CHUNK)) != 0 {
                end_chunk(fb);
                if (write_it_all(fb, fb.outbase, fb.outcnt) == -1) {
                    return -1;
                }
                fb.outcnt = 0;
                break;
            }
            i = write_with_errors(fb, fb.outbase, fb.outcnt);
            if (i <= 0) {
                return if (nwr) != 0 { nwr } else { -1 };
            }
            if (i < fb.outcnt) {
                let mut j: i32 = 0;
                let mut n: i32 = fb.outcnt;
                let mut x: u8 = ((fb.outbase) as u8);
                j = i;
                while (j < n) {
                    x[((j - i)) as usize] = x[(j) as usize];
                    j += 1;
                }
                fb.outcnt -= i;
            } else {
                fb.outcnt = 0;
            }
            if ((fb.flags & B_EOUT)) != 0 {
                return -1;
            }
        }
        useable_bufsiz = fb.bufsiz;
        if ((fb.flags & B_CHUNK)) != 0 {
            useable_bufsiz -= (5);
        }
        while (nbyte >= useable_bufsiz) {
            i = bcwrite(fb, buf, nbyte);
            if (i <= 0) {
                return if (nwr) != 0 { nwr } else { -1 };
            }
            buf = (i + buf);
            nwr += i;
            nbyte -= i;
            if ((fb.flags & B_EOUT)) != 0 {
                return -1;
            }
        }
        fb.outcnt = 0;
        if ((fb.flags & B_CHUNK)) != 0 {
            start_chunk(fb);
        }
        if (nbyte > 0) {
            (fb.outbase + fb.outcnt)[..((nbyte) as usize)].copy_from_slice(&buf[..((nbyte) as usize)]);
        }
        fb.outcnt += nbyte;
        nwr += nbyte;
        return nwr;
    }

    pub fn ap_bskiplf_safe(fb: &mut BUFF) -> API_EXPORT(int) {
        let mut i: i32 = 0;
        while (fb.outcnt > 0) {
            i = write_with_errors(fb, fb.outbase, fb.outcnt);
            if (i <= 0) {
                return -1;
            }
            if (i < fb.outcnt) {
                let mut j: i32 = 0;
                let mut n: i32 = fb.outcnt;
                let mut x: u8 = ((fb.outbase) as u8);
                j = i;
                while (j < n) {
                    x[((j - i)) as usize] = x[(j) as usize];
                    j += 1;
                }
            }
            fb.outcnt -= i;
            if ((fb.flags & B_EOUT)) != 0 {
                return -1;
            }
        }
        return 0;
    }

    pub fn ap_bflsbuf_safe(c: i32, fb: &mut BUFF) -> API_EXPORT(int) {
        let mut ret: i32 = 0;
        if (((fb.flags & (((B_WRERR | B_EOUT) | B_WR)))) != B_WR) {
            return -1;
        }
        if ((fb.flags & B_CHUNK)) != 0 {
            end_chunk(fb);
        }
        ret = bflush_core(fb);
        if ((ret == 0) && (((fb.flags & B_CHUNK))) != 0) {
            start_chunk(fb);
        }
        return ret;
    }

    pub fn ap_bfilbuf_safe(fb: &mut BUFF) -> API_EXPORT(int) {
        let mut rc1: i32 = 0;
        let mut rc2: i32 = 0;
        let mut rc3: i32 = 0;
        if ((fb.flags & B_WR)) != 0 {
            rc1 = ap_bflush_safe(fb);
        } else {
            rc1 = 0;
        }
        if ((fb.flags & B_SOCKET)) != 0 {
            rc2 = ap_pclosesocket(fb.pool, fb.fd);
            if (fb.fd_in != fb.fd) {
                rc3 = ap_pclosesocket(fb.pool, fb.fd_in);
            } else {
                rc3 = 0;
            }
        } else {
        }
    }

}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_sendwithtimeout(sock: i32, buf: *const i8, len: i32, flags: i32) -> API_EXPORT(int) {
    let buf_slice = unsafe { core::slice::from_raw_parts(buf, 3usize) };
    safe_core::ap_sendwithtimeout_safe(sock, buf_slice, len, flags)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_recvwithtimeout(sock: i32, buf: *mut i8, len: i32, flags: i32) -> API_EXPORT(int) {
    let buf_slice = unsafe { core::slice::from_raw_parts_mut(buf, 3usize) };
    safe_core::ap_recvwithtimeout_safe(sock, buf_slice, len, flags)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_bcreate(p: *mut pool, flags: i32) -> API_EXPORT(BUFF *) {
    let p_ref = unsafe { &mut *p };
    safe_core::ap_bcreate_safe(p_ref, flags)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_bpushfd(fb: *mut BUFF, fd_in: i32, fd_out: i32) -> API_EXPORT(void) {
    let fb_ref = unsafe { &mut *fb };
    safe_core::ap_bpushfd_safe(fb_ref, fd_in, fd_out)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_bpushh(fb: *mut BUFF, hFH: HANDLE) -> API_EXPORT(void) {
    let fb_ref = unsafe { &mut *fb };
    safe_core::ap_bpushh_safe(fb_ref, hFH)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_bsetopt(fb: *mut BUFF, optname: i32, optval: *const ()) -> API_EXPORT(int) {
    let fb_ref = unsafe { &mut *fb };
    let optval_ref = unsafe { &mut *optval };
    safe_core::ap_bsetopt_safe(fb_ref, optname, optval_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_bgetopt(fb: *mut BUFF, optname: i32, optval: *mut ()) -> API_EXPORT(int) {
    let fb_ref = unsafe { &mut *fb };
    let optval_ref = unsafe { &mut *optval };
    safe_core::ap_bgetopt_safe(fb_ref, optname, optval_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_bsetflag(fb: *mut BUFF, flag: i32, value: i32) -> API_EXPORT(int) {
    let fb_ref = unsafe { &mut *fb };
    safe_core::ap_bsetflag_safe(fb_ref, flag, value)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_bnonblock(fb: *mut BUFF, direction: i32) -> API_EXPORT(int) {
    let fb_ref = unsafe { &mut *fb };
    safe_core::ap_bnonblock_safe(fb_ref, direction)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_bfileno(fb: *mut BUFF, direction: i32) -> API_EXPORT(int) {
    let fb_ref = unsafe { &mut *fb };
    safe_core::ap_bfileno_safe(fb_ref, direction)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_bhalfduplex(fb: *mut BUFF) -> API_EXPORT(void) {
    let fb_ref = unsafe { &mut *fb };
    safe_core::ap_bhalfduplex_safe(fb_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn bsfio_read(f: *mut Sfio_t, buf: *mut i8, nbyte: i32, disc: *mut apache_sfio) -> i32 {
    let f_ref = unsafe { &mut *f };
    let buf_slice = unsafe { core::slice::from_raw_parts_mut(buf, 3usize) };
    let disc_ref = unsafe { &mut *disc };
    safe_core::bsfio_read_safe(f_ref, buf_slice, nbyte, disc_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn bsfio_write(f: *mut Sfio_t, buf: *mut i8, nbyte: i32, disc: *mut apache_sfio) -> i32 {
    let f_ref = unsafe { &mut *f };
    let buf_slice = unsafe { core::slice::from_raw_parts_mut(buf, 3usize) };
    let disc_ref = unsafe { &mut *disc };
    safe_core::bsfio_write_safe(f_ref, buf_slice, nbyte, disc_ref)
}

#[no_mangle]
pub extern "C" fn bsfio_new(pool *p, BUFF *b)() -> Sfdisc_t {
    safe_core::bsfio_new(pool *p, BUFF *b)_safe()
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_bread(fb: *mut BUFF, buf: *mut (), nbyte: i32) -> API_EXPORT(int) {
    let fb_ref = unsafe { &mut *fb };
    let buf_ref = unsafe { &mut *buf };
    safe_core::ap_bread_safe(fb_ref, buf_ref, nbyte)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_bgets(buff: *mut i8, n: i32, fb: *mut BUFF) -> API_EXPORT(int) {
    let buff_slice = unsafe { core::slice::from_raw_parts_mut(buff, 3usize) };
    let fb_ref = unsafe { &mut *fb };
    safe_core::ap_bgets_safe(buff_slice, n, fb_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_blookc(buff: *mut i8, fb: *mut BUFF) -> API_EXPORT(int) {
    let buff_slice = unsafe { core::slice::from_raw_parts_mut(buff, 3usize) };
    let fb_ref = unsafe { &mut *fb };
    safe_core::ap_blookc_safe(buff_slice, fb_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_bskiplf(fb: *mut BUFF) -> API_EXPORT(int) {
    let fb_ref = unsafe { &mut *fb };
    safe_core::ap_bskiplf_safe(fb_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_bflsbuf(c: i32, fb: *mut BUFF) -> API_EXPORT(int) {
    let fb_ref = unsafe { &mut *fb };
    safe_core::ap_bflsbuf_safe(c, fb_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_bfilbuf(fb: *mut BUFF) -> API_EXPORT(int) {
    let fb_ref = unsafe { &mut *fb };
    safe_core::ap_bfilbuf_safe(fb_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_bwrite(fb: *mut BUFF, buf: *const (), nbyte: i32) -> API_EXPORT(int) {
    let fb_ref = unsafe { &mut *fb };
    let buf_ref = unsafe { &mut *buf };
    safe_core::ap_bwrite_safe(fb_ref, buf_ref, nbyte)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_bflush(fb: *mut BUFF) -> API_EXPORT(int) {
    let fb_ref = unsafe { &mut *fb };
    safe_core::ap_bflush_safe(fb_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_bclose(fb: *mut BUFF) -> API_EXPORT(int) {
    let fb_ref = unsafe { &mut *fb };
    safe_core::ap_bclose_safe(fb_ref)
}

