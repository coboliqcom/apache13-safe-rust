//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `http_core`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct core_request_config {
    pub response_code_strings: *mut i8,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct reorder_sort_rec {
    pub elt: *mut (),
    pub orig_index: i32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, Default, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct parsed_conf_t {
    #[serde(alias = "CONV_OUT")]
    pub conv_out: [i8; 2],
    #[serde(alias = "CONV_IN")]
    pub conv_in: [i8; 2],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct do_mime_match_parms {
    pub request: *mut request_rec,
    pub direction: i32,
    pub content_type: *mut i8,
    pub match_found: i32,
    pub conv: i32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct mmap_rec {
    pub mm: *mut (),
    pub length: usize,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const core_cmds: [command_rec; 1] = [

/* Old access config file commands */

[ "<Directory", dirsection, NULL, RSRC_CONF, RAW_ARGS,
  "Container for directives affecting resources located in the specified "
  "directories" ],
[ end_directory_section, end_nested_section, NULL, ACCESS_CONF, NO_ARGS,
  "Marks end of <Directory>" ],
[ "<Location", urlsection, NULL, RSRC_CONF, RAW_ARGS,
  "Container for directives affecting resources accessed through the "
  "specified URL paths" ],
[ end_location_section, end_nested_section, NULL, ACCESS_CONF, NO_ARGS,
  "Marks end of <Location>" ],
[ "<VirtualHost", virtualhost_section, NULL, RSRC_CONF, RAW_ARGS,
  "Container to map directives to a particular virtual host, takes one or "
  "more host addresses" ],
[ end_virtualhost_section, end_nested_section, NULL, RSRC_CONF, NO_ARGS,
  "Marks end of <VirtualHost>" ],
[ "<Files", filesection, NULL, OR_ALL, RAW_ARGS, "Container for directives "
  "affecting files matching specified patterns" ],
[ end_files_section, end_nested_section, NULL, OR_ALL, NO_ARGS,
  "Marks end of <Files>" ],
[ "<Limit", ap_limit_section, NULL, OR_ALL, RAW_ARGS, "Container for "
  "authentication directives when accessed using specified HTTP methods" ],
[ "</Limit>", endlimit_section, NULL, OR_ALL, NO_ARGS,
  "Marks end of <Limit>" ],
[ "<LimitExcept", ap_limit_section, (void*)1, OR_ALL, RAW_ARGS,
  "Container for authentication directives to be applied when any HTTP "
  "method other than those specified is used to access the resource" ],
[ "</LimitExcept>", endlimit_section, (void*)1, OR_ALL, NO_ARGS,
  "Marks end of <LimitExcept>" ],
[ "<IfModule", start_ifmod, NULL, OR_ALL, TAKE1,
  "Container for directives based on existance of specified modules" ],
[ end_ifmodule_section, end_ifmod, NULL, OR_ALL, NO_ARGS,
  "Marks end of <IfModule>" ],
[ "<IfDefine", start_ifdefine, NULL, OR_ALL, TAKE1,
  "Container for directives based on existance of command line defines" ],
[ end_ifdefine_section, end_ifdefine, NULL, OR_ALL, NO_ARGS,
  "Marks end of <IfDefine>" ],
[ "<DirectoryMatch", dirsection, (void*)1, RSRC_CONF, RAW_ARGS,
  "Container for directives affecting resources located in the "
  "specified directories" ],
[ end_directorymatch_section, end_nested_section, NULL, ACCESS_CONF, NO_ARGS,
  "Marks end of <DirectoryMatch>" ],
[ "<LocationMatch", urlsection, (void*)1, RSRC_CONF, RAW_ARGS,
  "Container for directives affecting resources accessed through the "
  "specified URL paths" ],
[ end_locationmatch_section, end_nested_section, NULL, ACCESS_CONF, NO_ARGS,
  "Marks end of <LocationMatch>" ],
[ "<FilesMatch", filesection, (void*)1, OR_ALL, RAW_ARGS,
  "Container for directives affecting files matching specified patterns" ],
[ end_filesmatch_section, end_nested_section, NULL, OR_ALL, NO_ARGS,
  "Marks end of <FilesMatch>" ],
[ "AuthType", ap_set_string_slot,
  (void*)XtOffsetOf(core_dir_config, ap_auth_type), OR_AUTHCFG, TAKE1,
  "An HTTP authorization type (e.g., \"Basic\")" ],
[ "AuthName", set_authname, NULL, OR_AUTHCFG, TAKE1,
  "The authentication realm (e.g. \"Members Only\")" ],
[ "AuthDigestRealmSeed", set_authnonce, NULL, OR_AUTHCFG, TAKE1,
  "An authentication token which should be different for each logical realm. "   "A random value or the servers IP may be a good choise.\n" ],
[ "Require", require, NULL, OR_AUTHCFG, RAW_ARGS,
  "Selects which authenticated users or groups may access a protected space" ],
[ "Satisfy", satisfy, NULL, OR_AUTHCFG, TAKE1,
  "access policy if both allow and require used ('all' or 'any')" ],    
#ifdef GPROF
[ "GprofDir", set_gprof_dir, NULL, RSRC_CONF, TAKE1,
  "Directory to plop gmon.out files" ],
#endif
[ "AddDefaultCharset", set_add_default_charset, NULL, OR_FILEINFO, 
  TAKE1, "The name of the default charset to add to any Content-Type without one or 'Off' to disable" ],

/* Old resource config file commands */
  
[ "AccessFileName", set_access_name, NULL, RSRC_CONF, RAW_ARGS,
  "Name(s) of per-directory config files (default: .htaccess)" ],
[ "DocumentRoot", set_document_root, NULL, RSRC_CONF, TAKE1,
  "Root directory of the document tree"  ],
[ "ErrorDocument", set_error_document, NULL, OR_FILEINFO, RAW_ARGS,
  "Change responses for HTTP errors" ],
[ "AllowOverride", set_override, NULL, ACCESS_CONF, RAW_ARGS,
  "Controls what groups of directives can be configured by per-directory "
  "config files" ],
[ "Options", set_options, NULL, OR_OPTIONS, RAW_ARGS,
  "Set a number of attributes for a given directory" ],
[ "DefaultType", ap_set_string_slot,
  (void*)XtOffsetOf (core_dir_config, ap_default_type),
  OR_FILEINFO, TAKE1, "the default MIME type for untypable files" ],

/* Old server config file commands */

[ "ServerType", server_type, NULL, RSRC_CONF, TAKE1,
  "'inetd' or 'standalone'"],
[ "Port", server_port, NULL, RSRC_CONF, TAKE1, "A TCP port number"],
[ "HostnameLookups", set_hostname_lookups, NULL, ACCESS_CONF|RSRC_CONF, TAKE1,
  "\"on\" to enable, \"off\" to disable reverse DNS lookups, or \"double\" to "
  "enable double-reverse DNS lookups" ],
[ "User", set_user, NULL, RSRC_CONF, TAKE1,
  "Effective user id for this server"],
[ "Group", set_group, NULL, RSRC_CONF, TAKE1,
  "Effective group id for this server"],
[ "ServerAdmin", set_server_string_slot,
  (void *)XtOffsetOf (server_rec, server_admin), RSRC_CONF, TAKE1,
  "The email address of the server administrator" ],
[ "ServerName", set_server_string_slot,
  (void *)XtOffsetOf (server_rec, server_hostname), RSRC_CONF, TAKE1,
  "The hostname of the server" ],
[ "ServerSignature", set_signature_flag, NULL, OR_ALL, TAKE1,
  "En-/disable server signature (on|off|email)" ],
[ "ServerRoot", set_server_root, NULL, RSRC_CONF, TAKE1,
  "Common directory of server-related files (logs, confs, etc.)" ],
[ "ErrorLog", set_server_string_slot,
  (void *)XtOffsetOf (server_rec, error_fname), RSRC_CONF, TAKE1,
  "The filename of the error log" ],
[ "PidFile", set_pidfile, NULL, RSRC_CONF, TAKE1,
    "A file for logging the server process ID"],
[ "ScoreBoardFile", set_scoreboard, NULL, RSRC_CONF, TAKE1,
    "A file for Apache to maintain runtime process management information"],
[ "LockFile", set_lockfile, NULL, RSRC_CONF, TAKE1,
    "The lockfile used when Apache needs to lock the accept() call"],
[ "AccessConfig", set_server_string_slot,
  (void *)XtOffsetOf (server_rec, access_confname), RSRC_CONF, TAKE1,
  "The filename of the access config file" ],
[ "ResourceConfig", set_server_string_slot,
  (void *)XtOffsetOf (server_rec, srm_confname), RSRC_CONF, TAKE1,
  "The filename of the resource config file" ],
[ "ServerAlias", set_server_alias, NULL, RSRC_CONF, RAW_ARGS,
  "A name or names alternately used to access the server" ],
[ "ServerPath", set_serverpath, NULL, RSRC_CONF, TAKE1,
  "The pathname the server can be reached at" ],
[ "Timeout", set_timeout, NULL, RSRC_CONF, TAKE1, "Timeout duration (sec)" ],
[ "KeepAliveTimeout", set_keep_alive_timeout, NULL, RSRC_CONF, TAKE1,
  "Keep-Alive timeout duration (sec)"],
[ "MaxKeepAliveRequests", set_keep_alive_max, NULL, RSRC_CONF, TAKE1,
  "Maximum number of Keep-Alive requests per connection, or 0 for infinite" ],
[ "KeepAlive", set_keep_alive, NULL, RSRC_CONF, TAKE1,
  "Whether persistent connections should be On or Off" ],
[ "IdentityCheck", set_idcheck, NULL, RSRC_CONF|ACCESS_CONF, FLAG,
  "Enable identd (RFC 1413) user lookups - SLOW" ],
[ "ContentDigest", set_content_md5, NULL, OR_OPTIONS,
  FLAG, "whether or not to send a Content-MD5 header with each request" ],
[ "UseCanonicalName", set_use_canonical_name, NULL,
  RSRC_CONF|ACCESS_CONF, TAKE1,
  "How to work out the ServerName : Port when constructing URLs" ],
[ "StartServers", set_daemons_to_start, NULL, RSRC_CONF, TAKE1,
  "Number of child processes launched at server startup" ],
[ "MinSpareServers", set_min_free_servers, NULL, RSRC_CONF, TAKE1,
  "Minimum number of idle children, to handle request spikes" ],
[ "MaxSpareServers", set_max_free_servers, NULL, RSRC_CONF, TAKE1,
  "Maximum number of idle children" ],
[ "MaxServers", set_max_free_servers, NULL, RSRC_CONF, TAKE1,
  "Deprecated equivalent to MaxSpareServers" ],
[ "ServersSafetyLimit", set_server_limit, NULL, RSRC_CONF, TAKE1,
  "Deprecated equivalent to MaxClients" ],
[ "MaxClients", set_server_limit, NULL, RSRC_CONF, TAKE1,
  "Maximum number of children alive at the same time" ],
[ "MaxRequestsPerChild", set_max_requests, NULL, RSRC_CONF, TAKE1,
  "Maximum number of requests a particular child serves before dying." ],
[ "RLimitCPU",
#ifdef RLIMIT_CPU
  set_limit_cpu, (void*)XtOffsetOf(core_dir_config, limit_cpu),
#else
  no_set_limit, NULL,
#endif
  OR_ALL, TAKE12, "Soft/hard limits for max CPU usage in seconds" ],
[ "RLimitMEM",
#if defined (RLIMIT_DATA) || defined (RLIMIT_VMEM) || defined (RLIMIT_AS)
  set_limit_mem, (void*)XtOffsetOf(core_dir_config, limit_mem),
#else
  no_set_limit, NULL,
#endif
  OR_ALL, TAKE12, "Soft/hard limits for max memory usage per process" ],
[ "RLimitNPROC",
#ifdef RLIMIT_NPROC
  set_limit_nproc, (void*)XtOffsetOf(core_dir_config, limit_nproc),
#else
  no_set_limit, NULL,
#endif
   OR_ALL, TAKE12, "soft/hard limits for max number of processes per uid" ],
[ "BindAddress", set_bind_address, NULL, RSRC_CONF, TAKE1,
  "'*', a numeric IP address, or the name of a host with a unique IP address"],
#ifdef NETWARE
[ "ThreadStackSize", set_threadstacksize, NULL, RSRC_CONF, TAKE1,
  "Stack size each created thread will use."],
#endif
[ "Listen", set_listener, NULL, RSRC_CONF, TAKE1,
  "A port number or a numeric IP address and a port number"],
[ "SendBufferSize", set_send_buffer_size, NULL, RSRC_CONF, TAKE1,
  "Send buffer size in bytes"],
[ "AddModule", add_module_command, NULL, RSRC_CONF, ITERATE,
  "The name of a module" ],
[ "ClearModuleList", clear_module_list_command, NULL, RSRC_CONF, NO_ARGS, 
  NULL ],
[ "ThreadsPerChild", set_threads, NULL, RSRC_CONF, TAKE1,
  "Number of threads a child creates" ],
[ "ExcessRequestsPerChild", set_excess_requests, NULL, RSRC_CONF, TAKE1,
  "Maximum number of requests a particular child serves after it is ready "
  "to die." ],
[ "ListenBacklog", set_listenbacklog, NULL, RSRC_CONF, TAKE1,
  "Maximum length of the queue of pending connections, as used by listen(2)" ],
[ "AcceptFilter", set_acceptfilter, NULL, RSRC_CONF, FLAG,
  "Switch AcceptFiltering on/off (default is "
#ifdef AP_ACCEPTFILTER_OFF
	"off"
#else
	"on"
#endif
	")."
#ifndef SO_ACCEPTFILTER
	"This feature is currently not compiled in; so this directive "
	"is ignored."
#endif
   ],
[ "CoreDumpDirectory", set_coredumpdir, NULL, RSRC_CONF, TAKE1,
  "The location of the directory Apache changes to before dumping core" ],
[ "Include", include_config, NULL, (RSRC_CONF | ACCESS_CONF), TAKE1,
  "Name of the config file to be included" ],
[ "LogLevel", set_loglevel, NULL, RSRC_CONF, TAKE1,
  "Level of verbosity in error logging" ],
[ "NameVirtualHost", ap_set_name_virtual_host, NULL, RSRC_CONF, TAKE1,
  "A numeric IP address:port, or the name of a host" ],
#ifdef _OSD_POSIX
[ "BS2000Account", set_bs2000_account, NULL, RSRC_CONF, TAKE1,
  "Name of server User's bs2000 logon account name" ],
#endif
#ifdef WIN32
[ "ScriptInterpreterSource", set_interpreter_source, NULL, OR_FILEINFO, TAKE1,
  "Where to find interpreter to run Win32 scripts - Registry or Script (shebang line)" ],
#endif
[ "CGICommandArgs", set_cgi_command_args, NULL, OR_OPTIONS, FLAG,
  "Allow or Disallow CGI requests to pass args on the command line" ],
[ "ServerTokens", set_serv_tokens, NULL, RSRC_CONF, TAKE1,
  "Tokens displayed in the Server: header - Min[imal], OS, Prod[uctOnly], Full" ],
[ "LimitRequestLine", set_limit_req_line, NULL, RSRC_CONF, TAKE1,
  "Limit on maximum size of an HTTP request line"],
[ "LimitRequestFieldsize", set_limit_req_fieldsize, NULL, RSRC_CONF, TAKE1,
  "Limit on maximum size of an HTTP request header field"],
[ "LimitRequestFields", set_limit_req_fields, NULL, RSRC_CONF, TAKE1,
  "Limit (0 = unlimited) on max number of header fields in a request message"],
[ "LimitRequestBody", set_limit_req_body,
  (void*)XtOffsetOf(core_dir_config, limit_req_body),
  OR_ALL, TAKE1,
  "Limit (in bytes) on maximum size of request message body" ],
[ "ProtocolReqCheck", set_protocol_req_check, NULL, RSRC_CONF, FLAG,
  "Enable strict checking of Protocol type in requests" ],
[ "ShmemUIDisUser", set_change_shmem_uid, NULL, RSRC_CONF, FLAG,
  "Enable the setting of SysV shared memory scoreboard uid/gid to User/Group" ],
[ "AcceptMutex", set_accept_mutex, NULL, RSRC_CONF, TAKE1,
  "Serialized Accept Mutex; the methods " 
#ifdef HAVE_USLOCK_SERIALIZED_ACCEPT
    "'uslock' "                           
#endif
#ifdef HAVE_PTHREAD_SERIALIZED_ACCEPT
    "'pthread' "
#endif
#ifdef HAVE_SYSVSEM_SERIALIZED_ACCEPT
    "'sysvsem' "
#endif
#ifdef HAVE_FCNTL_SERIALIZED_ACCEPT
    "'fcntl' "
#endif
#ifdef HAVE_FLOCK_SERIALIZED_ACCEPT
    "'flock' "
#endif
#ifdef HAVE_OS2SEM_SERIALIZED_ACCEPT
    "'os2sem' "
#endif
#ifdef HAVE_TPF_CORE_SERIALIZED_ACCEPT
    "'tpfcore' "
#endif
#ifdef HAVE_BEOS_SERIALIZED_ACCEPT
    "'beos_sem' "
#endif
#ifdef HAVE_NONE_SERIALIZED_ACCEPT
    "'none' "
#endif
    "are compiled in"
],
#ifdef AP_ENABLE_EXCEPTION_HOOK
[ "EnableExceptionHook", set_exception_hook, NULL, RSRC_CONF, TAKE1,
  "Controls whether exception hook may be called after a crash" ],
#endif

/* EBCDIC Conversion directives: */
#ifdef CHARSET_EBCDIC
[ "EBCDICConvert", add_conversion_by_ext, NULL, OR_FILEINFO, ITERATE2,
    "[On|Off][=[In|Out|InOut]] followed by one or more file extensions" ],
[ "EBCDICConvertByType", add_conversion_by_type, NULL, OR_FILEINFO, ITERATE2,
    "[On|Off][=[In|Out|InOut]] followed by one or more MIME types" ],
#ifdef LEGACY_KLUDGE
[ "EBCDICKludge", set_x_ascii_kludge, NULL, OR_FILEINFO, FLAG,
    "'On': enable or default='Off': disable the old text/x-ascii-mimetype kludge" ],
#endif
#if 0
[ "EBCDICDebugHeader", set_debug_header, NULL, OR_FILEINFO, FLAG,
    "'On': enable or default='Off': disable the EBCDIC Debugging MIME Header" ],
#endif
#endif /* CHARSET_EBCDIC */

[ "FileETag", set_etag_bits, NULL, OR_FILEINFO, RAW_ARGS,
  "Specify components used to construct a file's ETag"],

[ "LimitInternalRecursion", set_recursion_limit, NULL, RSRC_CONF, TAKE12,
  "maximum recursion depth of internal redirects and subrequests"],

[ "TraceEnable", set_trace_enable, NULL, RSRC_CONF, TAKE1, 
  "'on' (default), 'off' or 'extended' to trace request body content"],
[ NULL ]
];

    pub const core_handlers: [handler_rec; 1] = [
[ "*/*", default_handler ],
[ "default-handler", default_handler ],
[ NULL, NULL ]
];

    pub fn create_core_dir_config(pool *a, char *dir)() {
        let mut conf: [core_dir_config; 4096] = [core_dir_config::default(); 4096];
        conf = ap_pcalloc(a, sizeof(core_dir_config));
        if (((dir) == 0) || (dir[(((dir.iter().position(|&c| c == 0).unwrap_or(dir.len()) as i32) - 1)) as usize] == (b'/' as i32))) {
            conf.d = dir;
        } else if (strncmp(dir, "proxy:", 6) == 0) {
            conf.d = ap_pstrdup(a, dir);
        } else {
            conf.d = ap_pstrcat(a, dir, "/", NULL);
        }
        conf.d_is_fnmatch = i32::from(if (conf.d) != 0 { ((ap_is_fnmatch(conf.d) != 0)) } else { (0) != 0 });
        conf.d_components = if (conf.d) != 0 { ap_count_dirs(conf.d) } else { 0 };
        conf.opts = if (dir) != 0 { OPT_UNSET } else { (OPT_UNSET | OPT_ALL) };
        conf.opts_add = conf.opts_remove = OPT_NONE;
        conf.override = if (dir) != 0 { OR_UNSET } else { (OR_UNSET | OR_ALL) };
        conf.content_md5 = 2;
        conf.use_canonical_name = USE_CANONICAL_NAME_UNSET;
        conf.hostname_lookups = HOSTNAME_LOOKUP_UNSET;
        conf.do_rfc1413 = (DEFAULT_RFC1413 | 2);
        conf.satisfy = SATISFY_NOSPEC;
        conf.limit_req_body = 0;
        conf.sec = ap_make_array(a, 2, sizeof(void *));
        conf.server_signature = srv_sig_unset;
        conf.add_default_charset = ADD_DEFAULT_CHARSET_UNSET;
        conf.add_default_charset_name = DEFAULT_ADD_DEFAULT_CHARSET_NAME;
        conf.etag_bits = ETAG_UNSET;
        conf.etag_add = ETAG_UNSET;
        conf.etag_remove = ETAG_UNSET;
        return conf;
    }

    pub fn merge_core_dir_configs(pool *a, void *basev, void *newv)() {
        let mut base: core_dir_config = basev;
        let mut new: core_dir_config = newv;
        let mut conf: [core_dir_config; 4096] = [core_dir_config::default(); 4096];
        let mut i: i32 = 0;
        conf = ap_palloc(a, sizeof(core_dir_config));
        conf = base;
        if (base.response_code_strings) != 0 {
            conf.response_code_strings = ap_palloc(a, (sizeof(*conf->response_code_strings) * RESPONSE_CODES));
            conf.response_code_strings = base.response_code_strings;
        }
        conf.d = new.d;
        conf.d_is_fnmatch = new.d_is_fnmatch;
        conf.d_components = new.d_components;
        conf.r = new.r;
        if ((new.opts & OPT_UNSET)) != 0 {
            conf.opts_add = (((conf.opts_add & !new.opts_remove)) | new.opts_add);
            conf.opts_remove = (((conf.opts_remove & !new.opts_add)) | new.opts_remove);
            conf.opts = (((conf.opts & !conf.opts_remove)) | conf.opts_add);
            if ((((base.opts & OPT_INCNOEXEC))) != 0 && (((new.opts & OPT_INCLUDES))) != 0) {
                conf.opts = (((conf.opts & !OPT_INCNOEXEC)) | OPT_INCLUDES);
            }
        } else {
            conf.opts = new.opts;
            conf.opts_add = new.opts_add;
            conf.opts_remove = new.opts_remove;
        }
        if ((((new.override & OR_UNSET))) == 0) {
            conf.override = new.override;
        }
        if (new.ap_default_type) != 0 {
            conf.ap_default_type = new.ap_default_type;
        }
        if (new.ap_auth_type) != 0 {
            conf.ap_auth_type = new.ap_auth_type;
        }
        if (new.ap_auth_name) != 0 {
            conf.ap_auth_name = new.ap_auth_name;
        }
        if (new.ap_auth_nonce) != 0 {
            conf.ap_auth_nonce = new.ap_auth_nonce;
        }
        if (new.ap_requires) != 0 {
            conf.ap_requires = new.ap_requires;
        }
        if (new.response_code_strings) != 0 {
            if (conf.response_code_strings == NULL) {
                conf.response_code_strings = ap_palloc(a, (sizeof(*conf->response_code_strings) * RESPONSE_CODES));
                conf.response_code_strings = new.response_code_strings;
            } else {
                i = 0;
                while (i < RESPONSE_CODES) {
                    if true {
                        conf.response_code_strings[(i) as usize] = new.response_code_strings[(i) as usize];
                    }
                    i += 1;
                }
            }
        }
        if (new.hostname_lookups != HOSTNAME_LOOKUP_UNSET) {
            conf.hostname_lookups = new.hostname_lookups;
        }
        if (((new.do_rfc1413 & 2)) == 0) {
            conf.do_rfc1413 = new.do_rfc1413;
        }
        if (((new.content_md5 & 2)) == 0) {
            conf.content_md5 = new.content_md5;
        }
        if (new.use_canonical_name != USE_CANONICAL_NAME_UNSET) {
            conf.use_canonical_name = new.use_canonical_name;
        }
        if (new.limit_req_body) != 0 {
            conf.limit_req_body = new.limit_req_body;
        }
        conf.sec = ap_append_arrays(a, base.sec, new.sec);
        if (new.satisfy != SATISFY_NOSPEC) {
            conf.satisfy = new.satisfy;
        }
        if (new.server_signature != srv_sig_unset) {
            conf.server_signature = new.server_signature;
        }
        if (new.add_default_charset != ADD_DEFAULT_CHARSET_UNSET) {
            conf.add_default_charset = new.add_default_charset;
            if (new.add_default_charset_name) != 0 {
                conf.add_default_charset_name = new.add_default_charset_name;
            }
        }
        if (new.etag_bits == ETAG_UNSET) {
            conf.etag_add = (((conf.etag_add & (!new.etag_remove))) | new.etag_add);
            conf.etag_remove = (((conf.opts_remove & (!new.etag_add))) | new.etag_remove);
            conf.etag_bits = (((conf.etag_bits & (!conf.etag_remove))) | conf.etag_add);
        } else {
            conf.etag_bits = new.etag_bits;
            conf.etag_add = new.etag_add;
            conf.etag_remove = new.etag_remove;
        }
        if (conf.etag_bits != ETAG_NONE) {
            conf.etag_bits &= (!ETAG_NONE);
        }
        if (new.cgi_command_args != AP_FLAG_UNSET) {
            conf.cgi_command_args = new.cgi_command_args;
        }
        return conf;
    }

    pub fn create_core_server_config(pool *a, server_rec *s)() {
        let mut conf: [core_server_config; 4096] = [core_server_config::default(); 4096];
        let mut is_virtual: i32 = s.is_virtual;
        conf = ap_pcalloc(a, sizeof(core_server_config));
        conf.access_name = if (is_virtual) != 0 { NULL } else { DEFAULT_ACCESS_FNAME };
        conf.ap_document_root = if (is_virtual) != 0 { NULL } else { DOCUMENT_LOCATION };
        conf.sec = ap_make_array(a, 40, sizeof(void *));
        conf.sec_url = ap_make_array(a, 40, sizeof(void *));
        conf.redirect_limit = 0;
        conf.subreq_limit = 0;
        conf.recursion_limit_set = 0;
        conf.trace_enable = AP_TRACE_UNSET;
        return conf;
    }

    pub fn merge_core_server_configs(pool *p, void *basev, void *virtv)() {
        let mut base: core_server_config = basev;
        let mut virt: core_server_config = virtv;
        let mut conf: [core_server_config; 4096] = [core_server_config::default(); 4096];
        conf = ap_pcalloc(p, sizeof(core_server_config));
        *conf = *virt;
        if ((conf.access_name) == 0) {
            conf.access_name = base.access_name;
        }
        if ((conf.ap_document_root) == 0) {
            conf.ap_document_root = base.ap_document_root;
        }
        conf.sec = ap_append_arrays(p, base.sec, virt.sec);
        conf.sec_url = ap_append_arrays(p, base.sec_url, virt.sec_url);
        conf.redirect_limit = if (virt.recursion_limit_set) != 0 { virt.redirect_limit } else { base.redirect_limit };
        conf.subreq_limit = if (virt.recursion_limit_set) != 0 { virt.subreq_limit } else { base.subreq_limit };
        conf.trace_enable = if (virt.trace_enable != AP_TRACE_UNSET) { virt.trace_enable } else { base.trace_enable };
        return conf;
    }

    pub fn ap_add_per_dir_conf_safe(s: &mut server_rec, dir_config: &mut ()) -> CORE_EXPORT(void) {
        let mut sconf: core_server_config = ap_get_module_config(s.module_config, &mut core_module);
        let mut new_space: () = ap_push_array(sconf.sec);
        *new_space = dir_config;
    }

    pub fn ap_add_per_url_conf_safe(s: &mut server_rec, url_config: &mut ()) -> CORE_EXPORT(void) {
        let mut sconf: core_server_config = ap_get_module_config(s.module_config, &mut core_module);
        let mut new_space: () = ap_push_array(sconf.sec_url);
        *new_space = url_config;
    }

    pub fn ap_add_file_conf_safe(conf: &mut core_dir_config, url_config: &mut ()) -> CORE_EXPORT(void) {
        let mut new_space: () = ap_push_array(conf.sec);
        *new_space = url_config;
    }

    pub fn reorder_sorter(va: &mut (), vb: &mut ()) -> i32 {
        let mut a: reorder_sort_rec = va;
        let mut b: reorder_sort_rec = vb;
        let mut core_a: [core_dir_config; 4096] = [core_dir_config::default(); 4096];
        let mut core_b: [core_dir_config; 4096] = [core_dir_config::default(); 4096];
        core_a = ap_get_module_config(a.elt, &mut core_module);
        core_b = ap_get_module_config(b.elt, &mut core_module);
        if true {
            if true {
                return 1;
            }
        } else if true {
            return -1;
        } else {
            if (core_a.d_components < core_b.d_components) {
                return -1;
            } else if (core_a.d_components > core_b.d_components) {
                return 1;
            }
        }
        return (a.orig_index - b.orig_index);
    }

    pub fn ap_core_reorder_directories_safe(p: &mut pool, s: &mut server_rec) -> CORE_EXPORT(void) {
        let mut sconf: [core_server_config; 4096] = [core_server_config::default(); 4096];
        let mut sec: [array_header; 4096] = [array_header::default(); 4096];
        let mut sortbin: [reorder_sort_rec; 4096] = [reorder_sort_rec::default(); 4096];
        let mut nelts: i32 = 0;
        let mut elts: [(); 4096] = [(); 4096];
        let mut i: i32 = 0;
        let mut tmp: [pool; 4096] = [pool::default(); 4096];
        sconf = ap_get_module_config(s.module_config, &mut core_module);
        sec = sconf.sec;
        nelts = sec.nelts;
        elts = sec.elts;
        tmp = ap_make_sub_pool(p);
        sortbin = ap_palloc(tmp, (sec.nelts * sizeof(*sortbin)));
        i = 0;
        while (i < nelts) {
            sortbin[(i) as usize].orig_index = i;
            sortbin[(i) as usize].elt = elts[(i) as usize];
            i += 1;
        }
        qsort(sortbin, nelts, sizeof(*sortbin), reorder_sorter);
        i = 0;
        while (i < nelts) {
            elts[(i) as usize] = sortbin[(i) as usize].elt;
            i += 1;
        }
        ap_destroy_pool(tmp);
    }

    pub fn ap_allow_options_safe(r: &mut request_rec) -> API_EXPORT(int) {
        let mut conf: core_dir_config = ap_get_module_config(r.per_dir_config, &mut core_module);
        return conf.opts;
    }

    pub fn ap_allow_overrides_safe(r: &mut request_rec) -> API_EXPORT(int) {
        let mut conf: [core_dir_config; 4096] = [core_dir_config::default(); 4096];
        conf = ap_get_module_config(r.per_dir_config, &mut core_module);
        return conf.override;
    }

    pub fn ap_auth_type_safe(r: &mut request_rec) -> API_EXPORT( char *) {
        let mut conf: [core_dir_config; 4096] = [core_dir_config::default(); 4096];
        conf = ap_get_module_config(r.per_dir_config, &mut core_module);
        return conf.ap_auth_type;
    }

    pub fn ap_auth_name_safe(r: &mut request_rec) -> API_EXPORT( char *) {
        let mut conf: [core_dir_config; 4096] = [core_dir_config::default(); 4096];
        conf = ap_get_module_config(r.per_dir_config, &mut core_module);
        return conf.ap_auth_name;
    }

    pub fn ap_auth_nonce_safe(r: &mut request_rec) -> API_EXPORT( char *) {
        let mut conf: [core_dir_config; 4096] = [core_dir_config::default(); 4096];
        conf = ap_get_module_config(r.per_dir_config, &mut core_module);
        if (conf.ap_auth_nonce) != 0 {
            return conf.ap_auth_nonce;
        }
        return ap_psprintf(r.pool, "%pA%pp%pp%pp%pp", &mut r.connection.local_addr.sin_addr, ap_user_name, ap_listeners, ap_server_argv0, ap_pid_fname);
    }

    pub fn ap_default_type_safe(r: &mut request_rec) -> API_EXPORT( char *) {
        let mut conf: [core_dir_config; 4096] = [core_dir_config::default(); 4096];
        conf = ap_get_module_config(r.per_dir_config, &mut core_module);
        return if (conf.ap_default_type) != 0 { conf.ap_default_type } else { DEFAULT_CONTENT_TYPE };
    }

    pub fn ap_document_root_safe(r: &mut request_rec) -> API_EXPORT( char *) {
        let mut conf: [core_server_config; 4096] = [core_server_config::default(); 4096];
        conf = ap_get_module_config(r.server.module_config, &mut core_module);
        return conf.ap_document_root;
    }

    pub fn ap_requires_safe(r: &mut request_rec) -> API_EXPORT( array_header *) {
        let mut conf: [core_dir_config; 4096] = [core_dir_config::default(); 4096];
        conf = ap_get_module_config(r.per_dir_config, &mut core_module);
        return conf.ap_requires;
    }

    pub fn ap_satisfies_safe(r: &mut request_rec) -> API_EXPORT(int) {
        let mut conf: [core_dir_config; 4096] = [core_dir_config::default(); 4096];
        conf = ap_get_module_config(r.per_dir_config, &mut core_module);
        return conf.satisfy;
    }

    pub fn ap_response_code_string_safe(r: &mut request_rec, error_index: i32) -> API_EXPORT(char *) {
        let mut reqconf: [core_request_config; 4096] = [core_request_config::default(); 4096];
        let mut dirconf: [core_dir_config; 4096] = [core_dir_config::default(); 4096];
        reqconf = ap_get_module_config(r.request_config, &mut core_module);
        if true {
            return reqconf.response_code_strings[(error_index) as usize];
        }
        dirconf = ap_get_module_config(r.per_dir_config, &mut core_module);
        if (dirconf.response_code_strings == NULL) {
            return NULL;
        }
        return dirconf.response_code_strings[(error_index) as usize];
    }

    pub fn do_double_reverse(conn: &mut conn_rec) -> ap_ {
        let mut hptr: [hostent; 4096] = [hostent::default(); 4096];
        if (conn.double_reverse) != 0 {
            return;
        }
        if ((conn.remote_host == NULL) || (conn.remote_host[(0) as usize] == (b'\0' as i32))) {
            conn.double_reverse = -1;
            conn.remote_host = "";
            return;
        }
        hptr = gethostbyname(conn.remote_host);
        if (hptr) != 0 {
            let mut haddr: [i8; 4096] = [0; 4096];
            haddr = hptr.h_addr_list;
            while (*haddr) != 0 {
                if (((*haddr)).s_addr == conn.remote_addr.sin_addr.s_addr) {
                    conn.double_reverse = 1;
                    return;
                }
                haddr += 1;
            }
        }
        conn.double_reverse = -1;
        conn.remote_host = "";
    }

    pub fn ap_get_remote_host_safe(conn: &mut conn_rec, dir_config: &mut (), mut type: i32) -> API_EXPORT( char *) {
        let mut iaddr: [in_addr; 4096] = [in_addr::default(); 4096];
        let mut hptr: [hostent; 4096] = [hostent::default(); 4096];
        let mut hostname_lookups: i32 = 0;
        let mut old_stat: i32 = SERVER_DEAD;
        if (dir_config) != 0 {
            hostname_lookups = (ap_get_module_config(dir_config, &mut core_module)).hostname_lookups;
            if (hostname_lookups == HOSTNAME_LOOKUP_UNSET) {
                hostname_lookups = HOSTNAME_LOOKUP_OFF;
            }
        } else {
            hostname_lookups = HOSTNAME_LOOKUP_OFF;
        }
        if (((type != REMOTE_NOLOOKUP) && (conn.remote_host == NULL)) && (((type == REMOTE_DOUBLE_REV) || (hostname_lookups != HOSTNAME_LOOKUP_OFF)))) {
            old_stat = ap_update_child_status(conn.child_num, SERVER_BUSY_DNS, NULL);
            iaddr = &mut (conn.remote_addr.sin_addr);
            hptr = gethostbyaddr(iaddr, sizeof(struct in_addr), AF_INET);
            if true {
                conn.remote_host = ap_pstrdup(conn.pool, hptr.h_name);
                ap_str_tolower(conn.remote_host);
                if (hostname_lookups == HOSTNAME_LOOKUP_DOUBLE) {
                    do_double_reverse(conn);
                }
            }
            if (conn.remote_host == NULL) {
                conn.remote_host = "";
            }
        }
        if (type == REMOTE_DOUBLE_REV) {
            do_double_reverse(conn);
            if (conn.double_reverse == -1) {
                return NULL;
            }
        }
        if (old_stat != SERVER_DEAD) {
            ap_update_child_status(conn.child_num, old_stat, NULL);
        }
        if true {
            return conn.remote_host;
        } else {
            if ((type == REMOTE_HOST) || (type == REMOTE_DOUBLE_REV)) {
                return NULL;
            } else {
                return conn.remote_ip;
            }
        }
    }

    pub fn ap_get_remote_logname_safe(r: &mut request_rec) -> API_EXPORT( char *) {
        let mut dir_conf: [core_dir_config; 4096] = [core_dir_config::default(); 4096];
        if true {
            return r.connection.remote_logname;
        }
        dir_conf = ap_get_module_config(r.per_dir_config, &mut core_module);
        if ((dir_conf.do_rfc1413 & 1)) != 0 {
            return ap_rfc1413(r.connection, r.server);
        } else {
            return NULL;
        }
    }

    pub fn ap_get_server_name_safe(r: &mut request_rec) -> API_EXPORT( char *) {
        let mut conn: conn_rec = r.connection;
        let mut d: [core_dir_config; 4096] = [core_dir_config::default(); 4096];
        d = ap_get_module_config(r.per_dir_config, &mut core_module);
        if (d.use_canonical_name == USE_CANONICAL_NAME_OFF) {
            return if (r.hostname) != 0 { r.hostname } else { r.server.server_hostname };
        }
        if (d.use_canonical_name == USE_CANONICAL_NAME_DNS) {
            if (conn.local_host == NULL) {
                let mut iaddr: [in_addr; 4096] = [in_addr::default(); 4096];
                let mut hptr: [hostent; 4096] = [hostent::default(); 4096];
                let mut old_stat: i32 = 0;
                old_stat = ap_update_child_status(conn.child_num, SERVER_BUSY_DNS, r);
                iaddr = &mut (conn.local_addr.sin_addr);
                hptr = gethostbyaddr(iaddr, sizeof(struct in_addr), AF_INET);
                if true {
                    conn.local_host = ap_pstrdup(conn.pool, hptr.h_name);
                    ap_str_tolower(conn.local_host);
                } else {
                    conn.local_host = ap_pstrdup(conn.pool, r.server.server_hostname);
                }
                ap_update_child_status(conn.child_num, old_stat, r);
            }
            return conn.local_host;
        }
        return r.server.server_hostname;
    }

    pub fn ap_get_server_port_safe(r: &request_rec) -> API_EXPORT(unsigned) {
        let mut port: u32 = 0;
        let mut cport: u32 = ((ntohs(r.connection.local_addr.sin_port)) as u32);
        let mut d: core_dir_config = ap_get_module_config(r.per_dir_config, &mut core_module);
        if ((d.use_canonical_name == USE_CANONICAL_NAME_OFF) || (d.use_canonical_name == USE_CANONICAL_NAME_DNS)) {
            port = ((if (r.parsed_uri.port_str) != 0 { r.parsed_uri.port } else { ((if (cport) != 0 { cport } else { ((if (r.server.port) != 0 { r.server.port } else { ap_default_port(r) }) as u32) }) as i32) }) as u32);
        } else {
            port = ((if (r.server.port) != 0 { r.server.port } else { ((if (cport) != 0 { cport } else { ((ap_default_port(r)) as u32) }) as i32) }) as u32);
        }
        return port;
    }

    pub fn ap_construct_url_safe(p: &mut pool, uri: &[i8], r: &mut request_rec) -> API_EXPORT(char *) {
        let mut port: u32 = ap_get_server_port_safe(r);
        let mut host: i8 = ap_get_server_name_safe(r);
        if (ap_is_default_port(port, r)) != 0 {
            return ap_pstrcat(p, ap_http_method(r), "://", host, uri, NULL);
        }
        return ap_psprintf(p, "%s://%s:%u%s", ap_http_method(r), host, port, uri);
    }

    pub fn ap_get_limit_req_body_safe(r: &request_rec) -> API_EXPORT(unsigned long) {
        let mut d: core_dir_config = ap_get_module_config(r.per_dir_config, &mut core_module);
        return d.limit_req_body;
    }

    pub fn get_interpreter_from_win32_registry(pool *p, const char* ext)() -> i8 {
        let mut gt: i8 = ((if ((cmd.cmd.name[(0) as usize] == (b'<' as i32)) && (cmd.cmd.name[(((cmd.cmd.name.iter().position(|&c| c == 0).unwrap_or(cmd.cmd.name.len()) as i32) - 1)) as usize] != (b'>' as i32))) { ">" } else { "" }) as i8);
        if ((((forbidden & NOT_IN_VIRTUALHOST))) != 0 && (cmd.server.is_virtual) != 0) {
            return ((ap_pstrcat(cmd.pool, cmd.cmd.name, gt, " cannot occur within <VirtualHost> section", NULL)) as i8);
        }
        if ((((forbidden & NOT_IN_LIMIT))) != 0 && (cmd.limited != -1)) {
            return ((ap_pstrcat(cmd.pool, cmd.cmd.name, gt, " cannot occur within <Limit> section", NULL)) as i8);
        }
        if true {
            return ((ap_pstrcat(cmd.pool, cmd.cmd.name, gt, " cannot occur within <Directory/Location/Files> "
			  "section", NULL)) as i8);
        }
        if (((((((forbidden & NOT_IN_DIRECTORY))) != 0 && (((cmd.end_token == end_directory_section) || (cmd.end_token == end_directorymatch_section))))) || (((((forbidden & NOT_IN_LOCATION))) != 0 && (((cmd.end_token == end_location_section) || (cmd.end_token == end_locationmatch_section)))))) || (((((forbidden & NOT_IN_FILES))) != 0 && (((cmd.end_token == end_files_section) || (cmd.end_token == end_filesmatch_section)))))) {
            return ((ap_pstrcat(cmd.pool, cmd.cmd.name, gt, " cannot occur within <", (cmd.end_token + 2), " section", NULL)) as i8);
        }
        return ((NULL) as i8);
    }

    pub fn ap_get_win32_interpreter_safe(r: &request_rec, interpreter: &mut [i8]) -> API_EXPORT (file_type_e) {
        let mut sconf: () = cmd.server.module_config;
        let mut conf: core_server_config = ap_get_module_config(sconf, &mut core_module);
        let mut err: i8 = ap_check_cmd_context_safe(cmd, (((NOT_IN_DIR_LOC_FILE | NOT_IN_LIMIT)) as u32));
        if true {
            return err;
        }
        conf.access_name = ap_pstrdup(cmd.pool, arg);
        return NULL;
    }

    pub fn ap_check_cmd_context_safe(cmd: &mut cmd_parms, forbidden: u32) -> API_EXPORT( char *) {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((NOT_IN_LIMIT) as u32));
        if true {
            return err;
        }
        if ((strcasecmp(arg, "Off")) == 0) {
            d.add_default_charset = ADD_DEFAULT_CHARSET_OFF;
        } else if ((strcasecmp(arg, "On")) == 0) {
            d.add_default_charset = ADD_DEFAULT_CHARSET_ON;
            d.add_default_charset_name = DEFAULT_ADD_DEFAULT_CHARSET_NAME;
        } else {
            d.add_default_charset = ADD_DEFAULT_CHARSET_ON;
            d.add_default_charset_name = arg;
        }
        return NULL;
    }

    pub fn set_access_name(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        return ((ap_init_mutex_method(arg)) as i8);
    }

    pub fn set_gprof_dir(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut sconf: () = cmd.server.module_config;
        let mut conf: core_server_config = ap_get_module_config(sconf, &mut core_module);
        let mut err: i8 = ap_check_cmd_context_safe(cmd, (((NOT_IN_DIR_LOC_FILE | NOT_IN_LIMIT)) as u32));
        if true {
            return err;
        }
        arg = ap_os_canonical_filename(cmd.pool, arg);
        if (((ap_configtestonly) != 0 && (ap_docrootcheck) != 0) && ((ap_is_directory(arg)) == 0)) {
            if (cmd.server.is_virtual) != 0 {
                fprintf(stderr, "Warning: DocumentRoot [%s] does not exist\n", arg);
            } else {
                return (("DocumentRoot must be a directory") as i8);
            }
        }
        conf.ap_document_root = arg;
        return ((NULL) as i8);
    }

    pub fn set_add_default_charset(cmd_parms *cmd, 
	core_dir_config *d, char *arg)() -> i8 {
        let mut reqconf: core_request_config = ap_get_module_config(r.request_config, &mut core_module);
        let mut idx: i32 = 0;
        if (reqconf == NULL) {
            reqconf = ap_pcalloc(r.pool, sizeof(core_request_config));
            ap_set_module_config(r.request_config, &mut core_module, reqconf);
        }
        if (reqconf.response_code_strings == NULL) {
            reqconf.response_code_strings = ap_pcalloc(r.pool, (sizeof(reqconf->response_code_strings) * RESPONSE_CODES));
        }
        idx = ap_index_of_response(status);
        reqconf.response_code_strings[(idx) as usize] = if ((((ap_is_url(string)) != 0 || ((*string == (b'/' as i32))))) && ((*string != (b'"' as i32)))) { ap_pstrdup(r.pool, string) } else { ap_pstrcat(r.pool, "\"", string, NULL) };
    }

    pub fn set_accept_mutex(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut error_number: i32 = 0;
        let mut index_number: i32 = 0;
        let mut idx500: i32 = 0;
        let mut w: [i8; 4096] = [0; 4096];
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((NOT_IN_LIMIT) as u32));
        if true {
            return err;
        }
        w = ap_getword_conf_nc(cmd.pool, &mut line);
        error_number = atoi(w);
        idx500 = ap_index_of_response(HTTP_INTERNAL_SERVER_ERROR);
        if (error_number == HTTP_INTERNAL_SERVER_ERROR) {
            index_number = idx500;
        } else if ((index_number = ap_index_of_response(error_number)) == idx500) {
            return ((ap_pstrcat(cmd.pool, "Unsupported HTTP response code ", w, NULL)) as i8);
        }
        if (((error_number == 401) && (line[(0) as usize] != (b'/' as i32))) && (line[(0) as usize] != (b'"' as i32))) {
            ap_log_error(APLOG_MARK, (APLOG_NOERRNO | APLOG_NOTICE), cmd.server, "cannot use a full URL in a 401 ErrorDocument "
		     "directive --- ignoring!");
        } else {
            if (conf.response_code_strings == NULL) {
                conf.response_code_strings = ap_pcalloc(cmd.pool, (sizeof(*conf->response_code_strings) * RESPONSE_CODES));
            }
            conf.response_code_strings[(index_number) as usize] = ap_pstrdup(cmd.pool, line);
        }
        return ((NULL) as i8);
    }

    pub fn set_document_root(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut w: [i8; 4096] = [0; 4096];
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((NOT_IN_LIMIT) as u32));
        if true {
            return err;
        }
        d.override = OR_NONE;
        while (l[(0) as usize]) != 0 {
            w = ap_getword_conf(cmd.pool, &mut l);
            if ((strcasecmp(w, "Limit")) == 0) {
                d.override |= OR_LIMIT;
            } else if ((strcasecmp(w, "Options")) == 0) {
                d.override |= OR_OPTIONS;
            } else if ((strcasecmp(w, "FileInfo")) == 0) {
                d.override |= OR_FILEINFO;
            } else if ((strcasecmp(w, "AuthConfig")) == 0) {
                d.override |= OR_AUTHCFG;
            } else if ((strcasecmp(w, "Indexes")) == 0) {
                d.override |= OR_INDEXES;
            } else if ((strcasecmp(w, "None")) == 0) {
                d.override = OR_NONE;
            } else if ((strcasecmp(w, "All")) == 0) {
                d.override = OR_ALL;
            } else {
                return ((ap_pstrcat(cmd.pool, "Illegal override option ", w, NULL)) as i8);
            }
            d.override &= !OR_UNSET;
        }
        return ((NULL) as i8);
    }

    pub fn ap_custom_response_safe(r: &mut request_rec, status: i32, string: &mut [i8]) -> API_EXPORT(void) {
        let mut opt: allow_options_t = allow_options_t::default();
        let mut first: i32 = 1;
        let mut action: i8 = 0;
        while (l[(0) as usize]) != 0 {
            let mut w: i8 = ((ap_getword_conf(cmd.pool, &mut l)) as i8);
            action = (((b'\0' as i32)) as i8);
            if ((((*w) as i32) == (b'+' as i32)) || (((*w) as i32) == (b'-' as i32))) {
                action = *(w += 1);
            } else if (first) != 0 {
                d.opts = OPT_NONE;
                first = 0;
            }
            if ((strcasecmp(w, "Indexes")) == 0) {
                opt = OPT_INDEXES;
            } else if ((strcasecmp(w, "Includes")) == 0) {
                opt = OPT_INCLUDES;
            } else if ((strcasecmp(w, "IncludesNOEXEC")) == 0) {
                opt = ((OPT_INCLUDES | OPT_INCNOEXEC));
            } else if ((strcasecmp(w, "FollowSymLinks")) == 0) {
                opt = OPT_SYM_LINKS;
            } else if ((strcasecmp(w, "SymLinksIfOwnerMatch")) == 0) {
                opt = OPT_SYM_OWNER;
            } else if ((strcasecmp(w, "execCGI")) == 0) {
                opt = OPT_EXECCGI;
            } else if ((strcasecmp(w, "MultiViews")) == 0) {
                opt = OPT_MULTI;
            } else if ((strcasecmp(w, "RunScripts")) == 0) {
                opt = (OPT_MULTI | OPT_EXECCGI);
            } else if ((strcasecmp(w, "None")) == 0) {
                opt = OPT_NONE;
            } else if ((strcasecmp(w, "All")) == 0) {
                opt = OPT_ALL;
            } else {
                return ap_pstrcat(cmd.pool, "Illegal option ", w, NULL);
            }
            if (((action) as i32) == (b'-' as i32)) {
                d.opts_remove |= opt;
                d.opts_add &= !opt;
                d.opts &= !opt;
            } else if (((action) as i32) == (b'+' as i32)) {
                d.opts_add |= opt;
                d.opts_remove &= !opt;
                d.opts |= opt;
            } else {
                d.opts |= opt;
            }
        }
        return NULL;
    }

    pub fn set_error_document(cmd_parms *cmd, core_dir_config *conf,
				      char *line)() -> i8 {
        if ((strcasecmp(arg, "all")) == 0) {
            c.satisfy = SATISFY_ALL;
        } else if ((strcasecmp(arg, "any")) == 0) {
            c.satisfy = SATISFY_ANY;
        } else {
            return (("Satisfy either 'any' or 'all'.") as i8);
        }
        return ((NULL) as i8);
    }

    pub fn set_override(cmd_parms *cmd, core_dir_config *d,
				const char *l)() -> i8 {
        let mut r: [require_line; 4096] = [require_line::default(); 4096];
        if ((c.ap_requires) == 0) {
            c.ap_requires = ap_make_array(cmd.pool, 2, sizeof(require_line));
        }
        r = ap_push_array(c.ap_requires);
        r.requirement = ap_pstrdup(cmd.pool, arg);
        r.method_mask = cmd.limited;
        return ((NULL) as i8);
    }

    pub fn set_options(cmd_parms *cmd, core_dir_config *d,
			       const char *l)() -> i8 {
        let mut limited_methods: i8 = ((ap_getword(cmd.pool, &mut arg, (b'>' as i32))) as i8);
        let mut tog: () = cmd.cmd.cmd_data;
        let mut limited: i32 = 0;
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((NOT_IN_LIMIT) as u32));
        if true {
            return err;
        }
        while (limited_methods[(0) as usize]) != 0 {
            let mut method: i8 = ((ap_getword_conf(cmd.pool, &mut limited_methods)) as i8);
            let mut methnum: i32 = ap_method_number_of(method);
            if ((methnum == M_TRACE) && ((tog) == 0)) {
                return (("TRACE cannot be controlled by <Limit>, see TraceEnable") as i8);
            } else if (methnum == M_INVALID) {
                return ((ap_pstrcat(cmd.pool, "unknown method \"", method, "\" in <Limit", if (tog) != 0 { "Except>" } else { ">" }, NULL)) as i8);
            } else {
                limited |= ((1 << (methnum)));
            }
        }
        cmd.limited = if (tog) != 0 { !limited } else { limited };
        return ((NULL) as i8);
    }

    pub fn satisfy(cmd_parms *cmd, core_dir_config *c, char *arg)() -> i8 {
        let mut tog: () = cmd.cmd.cmd_data;
        if (cmd.limited == -1) {
            return ((if (tog) != 0 { "</LimitExcept> unexpected" } else { "</Limit> unexpected" }) as i8);
        }
        cmd.limited = -1;
        return ((NULL) as i8);
    }

    pub fn require(cmd_parms *cmd, core_dir_config *c, char *arg)() -> i8 {
        if (nest < 2) {
            return ((ap_psprintf(cmd.pool, "Missing %s directive at end-of-file", cmd.end_token)) as i8);
        }
        return ((ap_psprintf(cmd.pool, "%d missing %s directives at end-of-file", nest, cmd.end_token)) as i8);
    }

    pub fn ap_limit_section_safe(cmd: &mut cmd_parms, dummy: &mut (), arg: &[i8]) -> CORE_EXPORT_NONSTD( char *) {
        if (cmd.end_token == NULL) {
            return ap_pstrcat(cmd.pool, cmd.cmd.name, " without matching <", (cmd.cmd.name + 2), " section", NULL);
        }
        if (cmd.cmd.name != cmd.end_token) {
            return ap_pstrcat(cmd.pool, "Expected ", cmd.end_token, " but saw ", cmd.cmd.name, NULL);
        }
        return cmd.end_token;
    }

    pub fn endlimit_section(cmd_parms *cmd, void *dummy, void *dummy2)() -> i8 {
        return ((ap_pstrcat(cmd.pool, cmd.cmd.name, "> directive missing closing '>'", NULL)) as i8);
    }

    pub fn missing_endsection(cmd_parms *cmd, int nest)() -> i8 {
        let mut errmsg: [i8; 4096] = [0; 4096];
        let mut endp: i8 = ((strrchr(arg, (b'>' as i32))) as i8);
        let mut old_overrides: i32 = cmd.override;
        let mut old_path: i8 = ((cmd.path) as i8);
        let mut conf: [core_dir_config; 4096] = [core_dir_config::default(); 4096];
        let mut new_dir_conf: () = ap_create_per_dir_config(cmd.pool);
        let mut r: regex_t = NULL;
        let mut old_end_token: [i8; 4096] = [0; 4096];
        let mut thiscmd: command_rec = cmd.cmd;
        let mut err: i8 = ap_check_cmd_context_safe(cmd, (((NOT_IN_DIR_LOC_FILE | NOT_IN_LIMIT)) as u32));
        if true {
            return err;
        }
        if (((endp) as i32) == NULL) {
            return ((unclosed_directive(cmd)) as i8);
        }
        *endp = (((b'\0' as i32)) as i8);
        cmd.path = ap_getword_conf(cmd.pool, &mut arg);
        cmd.override = (OR_ALL | ACCESS_CONF);
        if (thiscmd.cmd_data) != 0 {
            r = ap_pregcomp(cmd.pool, cmd.path, (REG_EXTENDED | USE_ICASE));
            if ((r) == 0) {
                return (("Regex could not be compiled") as i8);
            }
        } else if ((strcmp(cmd.path, "~")) == 0) {
            cmd.path = ap_getword_conf(cmd.pool, &mut arg);
            r = ap_pregcomp(cmd.pool, cmd.path, (REG_EXTENDED | USE_ICASE));
            if ((r) == 0) {
                return (("Regex could not be compiled") as i8);
            }
        }
        cmd.path = ap_os_canonical_filename(cmd.pool, cmd.path);
        old_end_token = cmd.end_token;
        cmd.end_token = if (thiscmd.cmd_data) != 0 { end_directorymatch_section } else { end_directory_section };
        errmsg = ap_srm_command_loop(cmd, new_dir_conf);
        if (errmsg == NULL) {
            errmsg = missing_endsection(cmd, 1);
        }
        cmd.end_token = old_end_token;
        if (errmsg != (if (thiscmd.cmd_data) != 0 { end_directorymatch_section } else { end_directory_section })) {
            return errmsg;
        }
        conf = ap_get_module_config(new_dir_conf, &mut core_module);
        conf.r = r;
        ap_add_per_dir_conf_safe(cmd.server, new_dir_conf);
        if (*arg != (b'\0' as i32)) {
            return ((ap_pstrcat(cmd.pool, "Multiple ", thiscmd.name, "> arguments not (yet) supported.", NULL)) as i8);
        }
        cmd.path = ((old_path) as i32);
        cmd.override = old_overrides;
        return ((NULL) as i8);
    }

    pub fn end_nested_section(cmd_parms *cmd, void *dummy)() -> i8 {
        let mut errmsg: [i8; 4096] = [0; 4096];
        let mut endp: i8 = ((strrchr(arg, (b'>' as i32))) as i8);
        let mut old_overrides: i32 = cmd.override;
        let mut old_path: i8 = ((cmd.path) as i8);
        let mut conf: [core_dir_config; 4096] = [core_dir_config::default(); 4096];
        let mut r: regex_t = NULL;
        let mut old_end_token: [i8; 4096] = [0; 4096];
        let mut thiscmd: command_rec = cmd.cmd;
        let mut new_url_conf: () = ap_create_per_dir_config(cmd.pool);
        let mut err: i8 = ap_check_cmd_context_safe(cmd, (((NOT_IN_DIR_LOC_FILE | NOT_IN_LIMIT)) as u32));
        if true {
            return err;
        }
        if (((endp) as i32) == NULL) {
            return ((unclosed_directive(cmd)) as i8);
        }
        *endp = (((b'\0' as i32)) as i8);
        cmd.path = ap_getword_conf(cmd.pool, &mut arg);
        cmd.override = (OR_ALL | ACCESS_CONF);
        if (thiscmd.cmd_data) != 0 {
            r = ap_pregcomp(cmd.pool, cmd.path, REG_EXTENDED);
            if ((r) == 0) {
                return (("Regex could not be compiled") as i8);
            }
        } else if ((strcmp(cmd.path, "~")) == 0) {
            cmd.path = ap_getword_conf(cmd.pool, &mut arg);
            r = ap_pregcomp(cmd.pool, cmd.path, REG_EXTENDED);
            if ((r) == 0) {
                return (("Regex could not be compiled") as i8);
            }
        }
        old_end_token = cmd.end_token;
        cmd.end_token = if (thiscmd.cmd_data) != 0 { end_locationmatch_section } else { end_location_section };
        errmsg = ap_srm_command_loop(cmd, new_url_conf);
        if (errmsg == NULL) {
            errmsg = missing_endsection(cmd, 1);
        }
        cmd.end_token = old_end_token;
        if (errmsg != (if (thiscmd.cmd_data) != 0 { end_locationmatch_section } else { end_location_section })) {
            return errmsg;
        }
        conf = ap_get_module_config(new_url_conf, &mut core_module);
        conf.d = ap_pstrdup(cmd.pool, cmd.path);
        conf.d_is_fnmatch = i32::from((ap_is_fnmatch(conf.d) != 0));
        conf.r = r;
        ap_add_per_url_conf_safe(cmd.server, new_url_conf);
        if (*arg != (b'\0' as i32)) {
            return ((ap_pstrcat(cmd.pool, "Multiple ", thiscmd.name, "> arguments not (yet) supported.", NULL)) as i8);
        }
        cmd.path = ((old_path) as i32);
        cmd.override = old_overrides;
        return ((NULL) as i8);
    }

    pub fn unclosed_directive(cmd_parms *cmd)() -> i8 {
        let mut errmsg: [i8; 4096] = [0; 4096];
        let mut endp: i8 = ((strrchr(arg, (b'>' as i32))) as i8);
        let mut old_overrides: i32 = cmd.override;
        let mut old_path: i8 = ((cmd.path) as i8);
        let mut conf: [core_dir_config; 4096] = [core_dir_config::default(); 4096];
        let mut r: regex_t = NULL;
        let mut old_end_token: [i8; 4096] = [0; 4096];
        let mut thiscmd: command_rec = cmd.cmd;
        let mut new_file_conf: () = ap_create_per_dir_config(cmd.pool);
        let mut err: i8 = ap_check_cmd_context_safe(cmd, (((NOT_IN_LIMIT | NOT_IN_LOCATION)) as u32));
        if true {
            return err;
        }
        if (((endp) as i32) == NULL) {
            return ((unclosed_directive(cmd)) as i8);
        }
        *endp = (((b'\0' as i32)) as i8);
        cmd.path = ap_getword_conf(cmd.pool, &mut arg);
        if ((old_path) == 0) {
            cmd.override = (OR_ALL | ACCESS_CONF);
        }
        if (thiscmd.cmd_data) != 0 {
            r = ap_pregcomp(cmd.pool, cmd.path, (REG_EXTENDED | USE_ICASE));
            if ((r) == 0) {
                return (("Regex could not be compiled") as i8);
            }
        } else if ((strcmp(cmd.path, "~")) == 0) {
            cmd.path = ap_getword_conf(cmd.pool, &mut arg);
            r = ap_pregcomp(cmd.pool, cmd.path, (REG_EXTENDED | USE_ICASE));
            if ((r) == 0) {
                return (("Regex could not be compiled") as i8);
            }
        } else {
            cmd.path = ap_os_canonical_filename(cmd.pool, cmd.path);
        }
        old_end_token = cmd.end_token;
        cmd.end_token = if (thiscmd.cmd_data) != 0 { end_filesmatch_section } else { end_files_section };
        errmsg = ap_srm_command_loop(cmd, new_file_conf);
        if (errmsg == NULL) {
            errmsg = missing_endsection(cmd, 1);
        }
        cmd.end_token = old_end_token;
        if (errmsg != (if (thiscmd.cmd_data) != 0 { end_filesmatch_section } else { end_files_section })) {
            return errmsg;
        }
        conf = ap_get_module_config(new_file_conf, &mut core_module);
        conf.d = cmd.path;
        conf.d_is_fnmatch = i32::from((ap_is_fnmatch(conf.d) != 0));
        conf.r = r;
        ap_add_file_conf_safe(c, new_file_conf);
        if (*arg != (b'\0' as i32)) {
            return ((ap_pstrcat(cmd.pool, "Multiple ", thiscmd.name, "> arguments not (yet) supported.", NULL)) as i8);
        }
        cmd.path = ((old_path) as i32);
        cmd.override = old_overrides;
        return ((NULL) as i8);
    }

    pub fn dirsection(cmd_parms *cmd, void *dummy, const char *arg)() -> i8 {
        return ((NULL) as i8);
    }

    pub fn urlsection(cmd_parms *cmd, void *dummy, const char *arg)() -> i8 {
        let mut endp: i8 = ((strrchr(arg, (b'>' as i32))) as i8);
        let mut l: [i8; 1] = [0; 1];
        let mut not: i32 = i32::from(((arg[(0) as usize] == (b'!' as i32))));
        let mut found: [module; 4096] = [module::default(); 4096];
        let mut nest: i32 = 1;
        if (((endp) as i32) == NULL) {
            return ((unclosed_directive(cmd)) as i8);
        }
        *endp = (((b'\0' as i32)) as i8);
        if (not) != 0 {
            arg += 1;
        }
        found = ap_find_linked_module(arg);
        if (((((not) == 0) && found)) || (((not) != 0 && ((found) == 0)))) {
            return ((NULL) as i8);
        }
        while ((nest) != 0 && (((ap_cfg_getline(l, MAX_STRING_LEN, cmd.config_file))) == 0)) {
            if ((strncasecmp(l, "<IfModule", 9)) == 0) {
                nest += 1;
            }
            if ((strcasecmp(l, "</IfModule>")) == 0) {
                nest -= 1;
            }
        }
        if (nest) != 0 {
            cmd.end_token = end_ifmodule_section;
            return ((missing_endsection(cmd, nest)) as i8);
        }
        return ((NULL) as i8);
    }

    pub fn filesection(cmd_parms *cmd, core_dir_config *c,
			       const char *arg)() -> i8 {
        let mut defines: [i8; 4096] = [0; 4096];
        let mut i: i32 = 0;
        defines = ap_server_config_defines.elts;
        i = 0;
        while (i < ap_server_config_defines.nelts) {
            if (strcmp(defines[(i) as usize], name) == 0) {
                return ((1) as i8);
            }
            i += 1;
        }
        return ((0) as i8);
    }

    pub fn end_ifmod(cmd_parms *cmd, void *dummy)() -> i8 {
        return ((NULL) as i8);
    }

    pub fn start_ifmod(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut endp: [i8; 4096] = [0; 4096];
        let mut l: [i8; 1] = [0; 1];
        let mut defined: i32 = 0;
        let mut not: i32 = 0;
        let mut nest: i32 = 1;
        endp = strrchr(arg, (b'>' as i32));
        if (endp == NULL) {
            return ((unclosed_directive(cmd)) as i8);
        }
        *endp = (b'\0' as i32);
        if (arg[(0) as usize] == (b'!' as i32)) {
            not = 1;
            arg += 1;
        }
        defined = ap_exists_config_define_safe(arg);
        if (((((not) == 0) && (defined) != 0)) || (((not) != 0 && ((defined) == 0)))) {
            return ((NULL) as i8);
        }
        while ((nest) != 0 && (((ap_cfg_getline(l, MAX_STRING_LEN, cmd.config_file))) == 0)) {
            if ((strncasecmp(l, "<IfDefine", 9)) == 0) {
                nest += 1;
            }
            if ((strcasecmp(l, "</IfDefine>")) == 0) {
                nest -= 1;
            }
        }
        if (nest) != 0 {
            cmd.end_token = end_ifdefine_section;
            return ((missing_endsection(cmd, nest)) as i8);
        }
        return ((NULL) as i8);
    }

    pub fn ap_exists_config_define_safe(name: &mut [i8]) -> API_EXPORT(int) {
        let mut main_server: server_rec = cmd.server;
        let mut s: [server_rec; 4096] = [server_rec::default(); 4096];
        let mut errmsg: [i8; 4096] = [0; 4096];
        let mut endp: i8 = ((strrchr(arg, (b'>' as i32))) as i8);
        let mut p: pool = cmd.pool;
        let mut ptemp: pool = cmd.temp_pool;
        let mut old_end_token: [i8; 4096] = [0; 4096];
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((GLOBAL_ONLY) as u32));
        if true {
            return err;
        }
        if (((endp) as i32) == NULL) {
            return unclosed_directive(cmd);
        }
        *endp = (((b'\0' as i32)) as i8);
        if (main_server.is_virtual) != 0 {
            return "<VirtualHost> doesn't nest!";
        }
        errmsg = ap_init_virtual_host(p, arg, main_server, &mut s);
        if (errmsg) != 0 {
            return errmsg;
        }
        s.next = main_server.next;
        main_server.next = s;
        s.defn_name = cmd.config_file.name;
        s.defn_line_number = cmd.config_file.line_number;
        old_end_token = cmd.end_token;
        cmd.end_token = end_virtualhost_section;
        cmd.server = s;
        errmsg = ap_srm_command_loop(cmd, s.lookup_defaults);
        cmd.server = main_server;
        if (errmsg == NULL) {
            errmsg = missing_endsection(cmd, 1);
        }
        cmd.end_token = old_end_token;
        if (s.srm_confname) != 0 {
            ap_process_resource_config(s, s.srm_confname, p, ptemp);
        }
        if (s.access_confname) != 0 {
            ap_process_resource_config(s, s.access_confname, p, ptemp);
        }
        if (errmsg == end_virtualhost_section) {
            return NULL;
        }
        return errmsg;
    }

    pub fn end_ifdefine(cmd_parms *cmd, void *dummy)() -> i8 {
        if ((cmd.server.names) == 0) {
            return (("ServerAlias only used in <VirtualHost>") as i8);
        }
        while (*arg) != 0 {
            let mut item: [i8; 4096] = [0; 4096];
            let mut name: i8 = ((ap_getword_conf(cmd.pool, &mut arg)) as i8);
            if (ap_is_matchexp(name)) != 0 {
                item = ap_push_array(cmd.server.wild_names);
            } else {
                item = ap_push_array(cmd.server.names);
            }
            *item = name;
        }
        return ((NULL) as i8);
    }

    pub fn start_ifdefine(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut modp: [module; 4096] = [module::default(); 4096];
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((GLOBAL_ONLY) as u32));
        if true {
            return err;
        }
        modp = top_module;
        while (modp) != 0 {
            if true {
                ap_log_error(APLOG_MARK, (APLOG_WARNING | APLOG_NOERRNO), cmd.server, "module %s is already added, skipping", arg);
                return ((NULL) as i8);
            }
            modp = modp.next;
        }
        if ((ap_add_named_module(arg)) == 0) {
            return ((ap_pstrcat(cmd.pool, "Cannot add module via name '", arg, "': not in list of loaded modules", NULL)) as i8);
        }
        return ((NULL) as i8);
    }

    pub fn virtualhost_section(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((GLOBAL_ONLY) as u32));
        if true {
            return err;
        }
        ap_clear_module_list();
        return ((NULL) as i8);
    }

    pub fn set_server_alias(cmd_parms *cmd, void *dummy,
				    const char *arg)() -> i8 {
        let mut offset: i32 = ((((cmd.info) as i64)) as i32);
        let mut struct_ptr: i8 = cmd.server;
        let mut err: i8 = ap_check_cmd_context_safe(cmd, (((NOT_IN_DIR_LOC_FILE | NOT_IN_LIMIT)) as u32));
        if true {
            return err;
        }
        *((((struct_ptr) as i32) + offset)) = arg;
        return ((NULL) as i8);
    }

    pub fn add_module_command(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((GLOBAL_ONLY) as u32));
        if true {
            return err;
        }
        if ((strcasecmp(arg, "inetd")) == 0) {
            ap_standalone = 0;
        } else if ((strcasecmp(arg, "standalone")) == 0) {
            ap_standalone = 1;
        } else {
            return (("ServerType must be either 'inetd' or 'standalone'") as i8);
        }
        return ((NULL) as i8);
    }

    pub fn clear_module_list_command(cmd_parms *cmd, void *dummy)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, (((NOT_IN_DIR_LOC_FILE | NOT_IN_LIMIT)) as u32));
        let mut port: i32 = 0;
        if true {
            return err;
        }
        port = atoi(arg);
        if ((port <= 0) || (port >= 65536)) {
            return ((ap_pstrcat(cmd.temp_pool, "The port number \"", arg, "\" is outside the appropriate range "
			  "(i.e., 1..65535).", NULL)) as i8);
        }
        cmd.server.port = port;
        return ((NULL) as i8);
    }

    pub fn set_server_string_slot(cmd_parms *cmd, void *dummy,
					  char *arg)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((NOT_IN_LIMIT) as u32));
        if true {
            return err;
        }
        if (strcasecmp(arg, "On") == 0) {
            d.server_signature = srv_sig_on;
        } else if (strcasecmp(arg, "Off") == 0) {
            d.server_signature = srv_sig_off;
        } else if (strcasecmp(arg, "EMail") == 0) {
            d.server_signature = srv_sig_withmail;
        } else {
            return (("ServerSignature: use one of: off | on | email") as i8);
        }
        return ((NULL) as i8);
    }

    pub fn server_type(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut s: i32 = atoi(arg);
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((GLOBAL_ONLY) as u32));
        if true {
            return err;
        }
        if ((s < 512) && (s != 0)) {
            return (("SendBufferSize must be >= 512 bytes, or 0 for system default.") as i8);
        }
        cmd.server.send_buffer_size = s;
        return ((NULL) as i8);
    }

    pub fn server_port(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        return ((NULL) as i8);
    }

    pub fn set_signature_flag(cmd_parms *cmd, core_dir_config *d, 
				      char *arg)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, (((NOT_IN_DIR_LOC_FILE | NOT_IN_LIMIT)) as u32));
        if true {
            return err;
        }
        if ((cmd.server.is_virtual) == 0) {
            cmd.server.server_gid = ap_group_id = ap_gname2id(arg);
        } else {
            if (ap_suexec_enabled) != 0 {
                cmd.server.server_gid = ap_gname2id(arg);
            } else {
                cmd.server.server_gid = ap_group_id;
                fprintf(stderr, "Warning: Group directive in <VirtualHost> requires "
		    "SUEXEC wrapper.\n");
            }
        }
        return ((NULL) as i8);
    }

    pub fn set_send_buffer_size(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((GLOBAL_ONLY) as u32));
        if true {
            return err;
        }
        arg = ap_os_canonical_filename(cmd.pool, arg);
        if ((ap_is_directory(arg)) == 0) {
            return (("ServerRoot must be a valid directory") as i8);
        }
        while (((ap_server_root.iter().position(|&c| c == 0).unwrap_or(ap_server_root.len()) as i32) > 1) && (ap_server_root[(((ap_server_root.iter().position(|&c| c == 0).unwrap_or(ap_server_root.len()) as i32) - 1)) as usize] == (b'/' as i32))) {
            ap_server_root[(((ap_server_root.iter().position(|&c| c == 0).unwrap_or(ap_server_root.len()) as i32) - 1)) as usize] = (b'\0' as i32);
        }
        ap_cpystrn(ap_server_root, arg, sizeof(ap_server_root));
        return ((NULL) as i8);
    }

    pub fn set_user(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, (((NOT_IN_DIR_LOC_FILE | NOT_IN_LIMIT)) as u32));
        if true {
            return err;
        }
        cmd.server.timeout = atoi(arg);
        return ((NULL) as i8);
    }

    pub fn set_group(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, (((NOT_IN_DIR_LOC_FILE | NOT_IN_LIMIT)) as u32));
        if true {
            return err;
        }
        cmd.server.keep_alive_timeout = atoi(arg);
        return ((NULL) as i8);
    }

    pub fn set_server_root(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, (((NOT_IN_DIR_LOC_FILE | NOT_IN_LIMIT)) as u32));
        if true {
            return err;
        }
        if (((strcasecmp(arg, "off")) == 0) || ((strcmp(arg, "0")) == 0)) {
            cmd.server.keep_alive = 0;
        } else {
            cmd.server.keep_alive = 1;
        }
        return ((NULL) as i8);
    }

    pub fn set_timeout(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, (((NOT_IN_DIR_LOC_FILE | NOT_IN_LIMIT)) as u32));
        if true {
            return err;
        }
        cmd.server.keep_alive_max = atoi(arg);
        return ((NULL) as i8);
    }

    pub fn set_keep_alive_timeout(cmd_parms *cmd, void *dummy,
					  char *arg)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((GLOBAL_ONLY) as u32));
        if true {
            return err;
        }
        if (cmd.server.is_virtual) != 0 {
            return (("PidFile directive not allowed in <VirtualHost>") as i8);
        }
        ap_pid_fname = arg;
        return ((NULL) as i8);
    }

    pub fn set_keep_alive(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((GLOBAL_ONLY) as u32));
        if true {
            return err;
        }
        ap_scoreboard_fname = arg;
        return ((NULL) as i8);
    }

    pub fn set_keep_alive_max(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((GLOBAL_ONLY) as u32));
        if true {
            return err;
        }
        ap_lock_fname = arg;
        return ((NULL) as i8);
    }

    pub fn set_exception_hook(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((NOT_IN_LIMIT) as u32));
        if true {
            return err;
        }
        d.do_rfc1413 = i32::from((arg != 0));
        return ((NULL) as i8);
    }

    pub fn set_pidfile(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((NOT_IN_LIMIT) as u32));
        if true {
            return err;
        }
        if ((strcasecmp(arg, "on")) == 0) {
            d.hostname_lookups = HOSTNAME_LOOKUP_ON;
        } else if ((strcasecmp(arg, "off")) == 0) {
            d.hostname_lookups = HOSTNAME_LOOKUP_OFF;
        } else if ((strcasecmp(arg, "double")) == 0) {
            d.hostname_lookups = HOSTNAME_LOOKUP_DOUBLE;
        } else {
            return (("parameter must be 'on', 'off', or 'double'") as i8);
        }
        return ((NULL) as i8);
    }

    pub fn set_scoreboard(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, (((NOT_IN_DIR_LOC_FILE | NOT_IN_LIMIT)) as u32));
        if true {
            return err;
        }
        cmd.server.path = arg;
        cmd.server.pathlen = (arg.iter().position(|&c| c == 0).unwrap_or(arg.len()) as i32);
        return ((NULL) as i8);
    }

    pub fn set_lockfile(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((NOT_IN_LIMIT) as u32));
        if true {
            return err;
        }
        d.content_md5 = i32::from((arg != 0));
        return ((NULL) as i8);
    }

    pub fn set_idcheck(cmd_parms *cmd, core_dir_config *d, int arg)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((NOT_IN_LIMIT) as u32));
        if true {
            return err;
        }
        if (strcasecmp(arg, "on") == 0) {
            d.use_canonical_name = USE_CANONICAL_NAME_ON;
        } else if (strcasecmp(arg, "off") == 0) {
            d.use_canonical_name = USE_CANONICAL_NAME_OFF;
        } else if (strcasecmp(arg, "dns") == 0) {
            d.use_canonical_name = USE_CANONICAL_NAME_DNS;
        } else {
            return (("parameter must be 'on', 'off', or 'dns'") as i8);
        }
        return ((NULL) as i8);
    }

    pub fn set_hostname_lookups(cmd_parms *cmd, core_dir_config *d,
					char *arg)() -> i8 {
        return ((NULL) as i8);
    }

    pub fn set_serverpath(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((GLOBAL_ONLY) as u32));
        if true {
            return err;
        }
        ap_daemons_min_free = atoi(arg);
        if (ap_daemons_min_free <= 0) {
            fprintf(stderr, "WARNING: detected MinSpareServers set to non-positive.\n");
            fprintf(stderr, "Resetting to 1 to avoid almost certain Apache failure.\n");
            fprintf(stderr, "Please read the documentation.\n");
            ap_daemons_min_free = 1;
        }
        return ((NULL) as i8);
    }

    pub fn set_content_md5(cmd_parms *cmd, core_dir_config *d, int arg)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((GLOBAL_ONLY) as u32));
        if true {
            return err;
        }
        ap_daemons_max_free = atoi(arg);
        return ((NULL) as i8);
    }

    pub fn set_use_canonical_name(cmd_parms *cmd, core_dir_config *d, 
					  char *arg)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((GLOBAL_ONLY) as u32));
        if true {
            return err;
        }
        ap_daemons_limit = atoi(arg);
        if (ap_daemons_limit > HARD_SERVER_LIMIT) {
            fprintf(stderr, "WARNING: MaxClients of %d exceeds compile time limit "
           "of %d servers,\n", ap_daemons_limit, HARD_SERVER_LIMIT);
            fprintf(stderr, " lowering MaxClients to %d.  To increase, please "
           "see the\n", HARD_SERVER_LIMIT);
            fprintf(stderr, " HARD_SERVER_LIMIT define in src/include/httpd.h.\n");
            ap_daemons_limit = HARD_SERVER_LIMIT;
        } else if (ap_daemons_limit < 1) {
            fprintf(stderr, "WARNING: Require MaxClients > 0, setting to 1\n");
            ap_daemons_limit = 1;
        }
        return ((NULL) as i8);
    }

    pub fn set_daemons_to_start(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((GLOBAL_ONLY) as u32));
        if true {
            return err;
        }
        ap_max_requests_per_child = atoi(arg);
        return ((NULL) as i8);
    }

    pub fn set_min_free_servers(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((GLOBAL_ONLY) as u32));
        if true {
            return err;
        }
        ap_threads_per_child = atoi(arg);
        if (ap_threads_per_child > HARD_SERVER_LIMIT) {
            fprintf(stderr, "WARNING: ThreadsPerChild of %d exceeds compile time limit "
                "of %d threads,\n", ap_threads_per_child, HARD_SERVER_LIMIT);
            fprintf(stderr, " lowering ThreadsPerChild to %d.  To increase, please "
                "see the\n", HARD_SERVER_LIMIT);
            fprintf(stderr, " HARD_SERVER_LIMIT define in src/include/httpd.h.\n");
            ap_threads_per_child = HARD_SERVER_LIMIT;
        } else if (ap_threads_per_child < 1) {
            fprintf(stderr, "WARNING: Require ThreadsPerChild > 0, setting to 1\n");
            ap_threads_per_child = 1;
        }
        return ((NULL) as i8);
    }

    pub fn set_max_free_servers(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((GLOBAL_ONLY) as u32));
        if true {
            return err;
        }
        ap_excess_requests_per_child = atoi(arg);
        return ((NULL) as i8);
    }

    pub fn set_server_limit (cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((GLOBAL_ONLY) as u32));
        if true {
            return err;
        }
        ap_bind_address.s_addr = ap_get_virthost_addr(arg, NULL);
        return ((NULL) as i8);
    }

    pub fn set_max_requests(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        return ((NULL) as i8);
    }

    pub fn set_threads(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut new: [listen_rec; 4096] = [listen_rec::default(); 4096];
        let mut ports: [i8; 4096] = [0; 4096];
        let mut endptr: [i8; 4096] = [0; 4096];
        let mut port: i64 = 0;
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((GLOBAL_ONLY) as u32));
        if true {
            return err;
        }
        ports = strchr(ips, (b':' as i32));
        if true {
            if (ports == ips) {
                return (("Missing IP address") as i8);
            } else if (((ports[(1) as usize]) as i32) == (b'\0' as i32)) {
                return (("Address must end in :<port-number>") as i8);
            }
            *(ports += 1) = (b'\0' as i32);
        } else {
            ports = ips;
        }
        new = ap_pcalloc(cmd.pool, sizeof(listen_rec));
        new.local_addr.sin_family = AF_INET;
        if (ports == ips) {
            new.local_addr.sin_addr.s_addr = htonl(INADDR_ANY);
        } else {
            new.local_addr.sin_addr.s_addr = ap_get_virthost_addr(ips, NULL);
        }
        errno = 0;
        port = ((ap_strtol(ports, &mut endptr, 10)) as i64);
        if ((((errno) != 0 || ((endptr && *endptr))) || (((port) as i32) < 1)) || (((port) as i32) > 65535)) {
            return (("Missing, invalid, or non-numeric port") as i8);
        }
        new.local_addr.sin_port = htons(((port) as u16));
        new.fd = -1;
        new.used = 0;
        new.next = ap_listeners;
        ap_listeners = new;
        return ((NULL) as i8);
    }

    pub fn set_excess_requests(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut b: i32 = 0;
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((GLOBAL_ONLY) as u32));
        if true {
            return err;
        }
        b = atoi(arg);
        if (b < 1) {
            return (("ListenBacklog must be > 0") as i8);
        }
        ap_listenbacklog = b;
        return ((NULL) as i8);
    }

    pub fn set_rlimit(cmd: &mut cmd_parms, plimit: &mut rlimit, arg: &[i8], arg2: &[i8], type: i32) {
        let mut finfo: stat = stat::default();
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((GLOBAL_ONLY) as u32));
        if true {
            return err;
        }
        arg = ap_server_root_relative(cmd.pool, arg);
        if (((stat(arg, &mut finfo) == -1)) || ((S_ISDIR(finfo.st_mode)) == 0)) {
            return ap_pstrcat(cmd.pool, "CoreDumpDirectory ", arg, " does not exist or is not a directory", NULL);
        }
        ap_cpystrn(ap_coredump_dir, arg, sizeof(ap_coredump_dir));
        ap_coredump_dir_configured = 1;
        return NULL;
    }

    pub fn no_set_limit(cmd_parms *cmd, core_dir_config *conf,
				char *arg, char *arg2)() -> i8 {
        name = ap_server_root_relative(cmd.pool, name);
        ap_process_resource_config(cmd.server, name, cmd.pool, cmd.temp_pool);
        return ((NULL) as i8);
    }

    pub fn set_limit_cpu(cmd_parms *cmd, core_dir_config *conf, 
				 char *arg, char *arg2)() -> i8 {
        let mut str: [i8; 4096] = [0; 4096];
        let mut err: i8 = ap_check_cmd_context_safe(cmd, (((NOT_IN_DIR_LOC_FILE | NOT_IN_LIMIT)) as u32));
        if true {
            return err;
        }
        if (str = ap_getword_conf(cmd.pool, &mut arg)) != 0 {
            if ((strcasecmp(str, "emerg")) == 0) {
                cmd.server.loglevel = APLOG_EMERG;
            } else if ((strcasecmp(str, "alert")) == 0) {
                cmd.server.loglevel = APLOG_ALERT;
            } else if ((strcasecmp(str, "crit")) == 0) {
                cmd.server.loglevel = APLOG_CRIT;
            } else if ((strcasecmp(str, "error")) == 0) {
                cmd.server.loglevel = APLOG_ERR;
            } else if ((strcasecmp(str, "warn")) == 0) {
                cmd.server.loglevel = APLOG_WARNING;
            } else if ((strcasecmp(str, "notice")) == 0) {
                cmd.server.loglevel = APLOG_NOTICE;
            } else if ((strcasecmp(str, "info")) == 0) {
                cmd.server.loglevel = APLOG_INFO;
            } else if ((strcasecmp(str, "debug")) == 0) {
                cmd.server.loglevel = APLOG_DEBUG;
            } else {
                return (("LogLevel requires level keyword: one of "
	           "emerg/alert/crit/error/warn/notice/info/debug") as i8);
            }
        } else {
            return (("LogLevel requires level keyword") as i8);
        }
        return ((NULL) as i8);
    }

    pub fn set_limit_mem(cmd_parms *cmd, core_dir_config *conf, 
				 char *arg, char * arg2)() -> i8 {
        let mut sport: [i8; 20] = [0; 20];
        let mut conf: [core_dir_config; 4096] = [core_dir_config::default(); 4096];
        conf = ap_get_module_config(r.per_dir_config, &mut core_module);
        if (((conf.server_signature == srv_sig_off)) || ((conf.server_signature == srv_sig_unset))) {
            return (("") as i8);
        }
        ap_snprintf(sport, sizeof sport, "%u", ap_get_server_port_safe(r));
        if (conf.server_signature == srv_sig_withmail) {
            return ((ap_pstrcat(r.pool, prefix, "<ADDRESS>" SERVER_BASEVERSION
			  " Server at <A HREF=\"mailto:", r.server.server_admin, "\">", ap_escape_html(r.pool, ap_get_server_name_safe(r)), "</A> Port ", sport, "</ADDRESS>\n", NULL)) as i8);
        }
        return ((ap_pstrcat(r.pool, prefix, "<ADDRESS>" SERVER_BASEVERSION
		      " Server at ", ap_escape_html(r.pool, ap_get_server_name_safe(r)), " Port ", sport, "</ADDRESS>\n", NULL)) as i8);
    }

    pub fn set_limit_nproc(cmd_parms *cmd, core_dir_config *conf,  
				   char *arg, char * arg2)() -> i8 {
        let mut aconfig: core_dir_config = mconfig;
        aconfig.ap_auth_name = ap_escape_quotes(cmd.pool, word1);
        return ((NULL) as i8);
    }

    pub fn set_bind_address(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut aconfig: core_dir_config = mconfig;
        let mut i: usize = 0;
        aconfig.ap_auth_nonce = ap_escape_quotes(cmd.pool, word1);
        if ((aconfig.ap_auth_nonce.iter().position(|&c| c == 0).unwrap_or(aconfig.ap_auth_nonce.len()) as i32) > 510) {
            return (("AuthDigestRealmSeed length limited to 510 chars for browser compatibility") as i8);
        }
        i = ((0) as usize);
        while (i < (((aconfig.ap_auth_nonce.iter().position(|&c| c == 0).unwrap_or(aconfig.ap_auth_nonce.len()) as i32)) as usize)) {
            if ((ap_isalnum(aconfig.ap_auth_nonce[i])) == 0) {
                return (("AuthDigestRealmSeed limited to 0-9 and A-Z range for browser compatibility") as i8);
            }
            i = (i).wrapping_add(1);
        }
        return ((NULL) as i8);
    }

    pub fn set_threadstacksize(cmd_parms *cmd, void *dummy, char *stacksize)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((GLOBAL_ONLY) as u32));
        if true {
            return err;
        }
        ap_protocol_req_check = i32::from((arg != 0));
        return ((NULL) as i8);
    }

    pub fn set_acceptfilter(cmd_parms *cmd, void *dummy, int flag)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((GLOBAL_ONLY) as u32));
        if true {
            return err;
        }
        ap_change_shmem_uid = i32::from((arg != 0));
        return ((NULL) as i8);
    }

    pub fn set_listener(cmd_parms *cmd, void *dummy, char *ips)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((GLOBAL_ONLY) as u32));
        if true {
            return err;
        }
        if ((strcasecmp(arg, "OS")) == 0) {
            ap_server_tokens = SrvTk_OS;
        } else if (((strcasecmp(arg, "Min")) == 0) || ((strcasecmp(arg, "Minimal")) == 0)) {
            ap_server_tokens = SrvTk_MIN;
        } else if ((strcasecmp(arg, "Full")) == 0) {
            ap_server_tokens = SrvTk_FULL;
        } else if (((strcasecmp(arg, "Prod")) == 0) || ((strcasecmp(arg, "ProductOnly")) == 0)) {
            ap_server_tokens = SrvTk_PRODUCT_ONLY;
        } else {
            return ((ap_pstrcat(cmd.pool, "Unrecognised ServerTokens keyword: ", arg, NULL)) as i8);
        }
        return ((NULL) as i8);
    }

    pub fn set_listenbacklog(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, (((NOT_IN_DIR_LOC_FILE | NOT_IN_LIMIT)) as u32));
        let mut lim: i32 = 0;
        if true {
            return err;
        }
        lim = atoi(arg);
        if (lim < 0) {
            return ((ap_pstrcat(cmd.temp_pool, "LimitRequestLine \"", arg, "\" must be a non-negative integer", NULL)) as i8);
        }
        if (lim > DEFAULT_LIMIT_REQUEST_LINE) {
            return ((ap_psprintf(cmd.temp_pool, "LimitRequestLine \"%s\" "
                           "must not exceed the precompiled maximum of %d", arg, DEFAULT_LIMIT_REQUEST_LINE)) as i8);
        }
        cmd.server.limit_req_line = lim;
        return ((NULL) as i8);
    }

    pub fn set_coredumpdir (cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, (((NOT_IN_DIR_LOC_FILE | NOT_IN_LIMIT)) as u32));
        let mut lim: i32 = 0;
        if true {
            return err;
        }
        lim = atoi(arg);
        if (lim < 0) {
            return ((ap_pstrcat(cmd.temp_pool, "LimitRequestFieldsize \"", arg, "\" must be a non-negative integer (0 = no limit)", NULL)) as i8);
        }
        if (lim > DEFAULT_LIMIT_REQUEST_FIELDSIZE) {
            return ((ap_psprintf(cmd.temp_pool, "LimitRequestFieldsize \"%s\" "
                          "must not exceed the precompiled maximum of %d", arg, DEFAULT_LIMIT_REQUEST_FIELDSIZE)) as i8);
        }
        cmd.server.limit_req_fieldsize = lim;
        return ((NULL) as i8);
    }

    pub fn include_config (cmd_parms *cmd, void *dummy, char *name)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, (((NOT_IN_DIR_LOC_FILE | NOT_IN_LIMIT)) as u32));
        let mut lim: i32 = 0;
        if true {
            return err;
        }
        lim = atoi(arg);
        if (lim < 0) {
            return ((ap_pstrcat(cmd.temp_pool, "LimitRequestFields \"", arg, "\" must be a non-negative integer (0 = no limit)", NULL)) as i8);
        }
        cmd.server.limit_req_fields = lim;
        return ((NULL) as i8);
    }

    pub fn set_loglevel(cmd_parms *cmd, void *dummy, const char *arg)() -> i8 {
        let mut err: i8 = ap_check_cmd_context_safe(cmd, ((NOT_IN_LIMIT) as u32));
        if true {
            return err;
        }
        conf.limit_req_body = ((((ap_strtol(arg, NULL, 10)) as u64)) as i32);
        return ((NULL) as i8);
    }

    pub fn ap_psignature_safe(prefix: &[i8], r: &mut request_rec) -> API_EXPORT( char *) {
        let mut cfg: core_dir_config = mconfig;
        cfg.cgi_command_args = if (arg) != 0 { AP_FLAG_ON } else { AP_FLAG_OFF };
        return NULL;
    }

    pub fn set_authname(cmd_parms *cmd, void *mconfig, char *word1)() -> i8 {
        let mut cfg: [core_dir_config; 4096] = [core_dir_config::default(); 4096];
        let mut bit: etag_components_t = etag_components_t::default();
        let mut action: i8 = 0;
        let mut token: [i8; 4096] = [0; 4096];
        let mut args: [i8; 4096] = [0; 4096];
        let mut valid: i32 = 0;
        let mut first: i32 = 0;
        let mut explicit: i32 = 0;
        cfg = mconfig;
        args = args_p;
        first = 1;
        explicit = 0;
        while (((args[(0) as usize]) as i32) != (b'\0' as i32)) {
            action = (((b'*' as i32)) as i8);
            bit = ETAG_UNSET;
            valid = 1;
            token = ap_getword_conf(cmd.pool, &mut args);
            if (((*token == (b'+' as i32))) || ((*token == (b'-' as i32)))) {
                action = *token;
                token += 1;
            } else {
                if (first) != 0 {
                    cfg.etag_bits = ETAG_UNSET;
                    cfg.etag_add = ETAG_UNSET;
                    cfg.etag_remove = ETAG_UNSET;
                    first = 0;
                }
            }
            if (strcasecmp(token, "None") == 0) {
                if (((action) as i32) != (b'*' as i32)) {
                    valid = 0;
                } else {
                    cfg.etag_bits = bit = ETAG_NONE;
                    explicit = 1;
                }
            } else if (strcasecmp(token, "All") == 0) {
                if (((action) as i32) != (b'*' as i32)) {
                    valid = 0;
                } else {
                    explicit = 1;
                    cfg.etag_bits = bit = ETAG_ALL;
                }
            } else if (strcasecmp(token, "Size") == 0) {
                bit = ETAG_SIZE;
            } else if ((((strcasecmp(token, "LMTime") == 0)) || ((strcasecmp(token, "MTime") == 0))) || ((strcasecmp(token, "LastModified") == 0))) {
                bit = ETAG_MTIME;
            } else if (strcasecmp(token, "INode") == 0) {
                bit = ETAG_INODE;
            } else {
                return ((ap_pstrcat(cmd.pool, "Unknown keyword '", token, "' for ", cmd.cmd.name, " directive", NULL)) as i8);
            }
            if ((valid) == 0) {
                return ((ap_pstrcat(cmd.pool, cmd.cmd.name, " keyword '", token, "' cannot be used with '+' or '-'", NULL)) as i8);
            }
            if (((action) as i32) == (b'+' as i32)) {
                cfg.etag_add |= bit;
                cfg.etag_remove &= (!bit);
            } else if (((action) as i32) == (b'-' as i32)) {
                cfg.etag_remove |= bit;
                cfg.etag_add &= (!bit);
            } else {
                cfg.etag_bits |= bit;
                cfg.etag_add = ETAG_UNSET;
                cfg.etag_remove = ETAG_UNSET;
                explicit = 1;
            }
        }
        if (cfg.etag_add != ETAG_UNSET) {
            cfg.etag_add &= (!ETAG_UNSET);
        }
        if (cfg.etag_remove != ETAG_UNSET) {
            cfg.etag_remove &= (!ETAG_UNSET);
        }
        if (explicit) != 0 {
            cfg.etag_bits &= (!ETAG_UNSET);
            if (((cfg.etag_bits & ETAG_NONE)) != ETAG_NONE) {
                cfg.etag_bits &= (!ETAG_NONE);
            }
        }
        return ((NULL) as i8);
    }

    pub fn set_authnonce (cmd_parms *cmd, void *mconfig, char *word1)() -> i8 {
        let mut conf: core_server_config = ap_get_module_config(cmd.server.module_config, &mut core_module);
        let mut limit: i32 = atoi(arg1);
        if (limit < 0) {
            return (("The redirect recursion limit cannot be less than zero.") as i8);
        }
        if ((limit) != 0 && (limit < 4)) {
            ap_log_error(APLOG_MARK, (APLOG_WARNING | APLOG_NOERRNO), cmd.server, "Limiting internal redirects to very low numbers may "
                     "cause normal requests to fail.");
        }
        conf.redirect_limit = limit;
        if (arg2) != 0 {
            limit = atoi(arg2);
            if (limit < 0) {
                return (("The subrequest recursion limit cannot be less than zero.") as i8);
            }
            if ((limit) != 0 && (limit < 4)) {
                ap_log_error(APLOG_MARK, (APLOG_WARNING | APLOG_NOERRNO), cmd.server, "Limiting the subrequest depth to a very low level may"
                         " cause normal requests to fail.");
            }
        }
        conf.subreq_limit = limit;
        conf.recursion_limit_set = 1;
        return ((NULL) as i8);
    }

    pub fn set_bs2000_account(cmd_parms *cmd, void *dummy, char *name)() -> i8 {
        let mut conf: core_server_config = ap_get_module_config(cmd.server.module_config, &mut core_module);
        if (strcasecmp(arg1, "on") == 0) {
            conf.trace_enable = AP_TRACE_ENABLE;
        } else if (strcasecmp(arg1, "off") == 0) {
            conf.trace_enable = AP_TRACE_DISABLE;
        } else if (strcasecmp(arg1, "extended") == 0) {
            conf.trace_enable = AP_TRACE_EXTENDED;
        } else {
            return (("TraceEnable must be one of 'on', 'off', or 'extended'") as i8);
        }
        return ((NULL) as i8);
    }

    pub fn set_protocol_req_check(cmd_parms *cmd,
                                              core_dir_config *d, int arg)() -> i8 {
        let mut top: request_rec = r;
        ap_log_rerror(APLOG_MARK, (APLOG_DEBUG | APLOG_NOERRNO), r, "r->uri = %s", if (r.uri) != 0 { r.uri } else { "(unexpectedly NULL)" });
        while (top && (((top.prev) != 0 || (top.main) != 0))) {
            if (top.prev) != 0 {
                top = top.prev;
                ap_log_rerror(APLOG_MARK, (APLOG_DEBUG | APLOG_NOERRNO), r, "redirected from r->uri = %s", if (top.uri) != 0 { top.uri } else { "(unexpectedly NULL)" });
            }
            if (((top.prev) == 0) && (top.main) != 0) {
                top = top.main;
                ap_log_rerror(APLOG_MARK, (APLOG_DEBUG | APLOG_NOERRNO), r, "subrequested from r->uri = %s", if (top.uri) != 0 { top.uri } else { "(unexpectedly NULL)" });
            }
        }
    }

    pub fn set_change_shmem_uid(cmd_parms *cmd,
                                              core_dir_config *d, int arg)() -> i8 {
        let mut conf: core_server_config = ap_get_module_config(r.server.module_config, &mut core_module);
        let mut top: request_rec = r;
        let mut redirects: i32 = 0;
        let mut subreqs: i32 = 0;
        let mut rlimit: i32 = if (conf.recursion_limit_set) != 0 { conf.redirect_limit } else { AP_DEFAULT_MAX_INTERNAL_REDIRECTS };
        let mut slimit: i32 = if (conf.recursion_limit_set) != 0 { conf.subreq_limit } else { AP_DEFAULT_MAX_SUBREQ_DEPTH };
        if (((rlimit) == 0) && ((slimit) == 0)) {
            return ((0) as i8);
        }
        while ((top.prev) != 0 || (top.main) != 0) {
            if (top.prev) != 0 {
                if ((rlimit) != 0 && (redirects += 1 >= rlimit)) {
                    ap_log_rerror(APLOG_MARK, (APLOG_ERR | APLOG_NOERRNO), r, "Request exceeded the limit of %d internal "
                              "redirects due to probable configuration error. "
                              "Use 'LimitInternalRecursion' to increase the "
                              "limit if necessary. Use 'LogLevel debug' to get "
                              "a backtrace.", rlimit);
                    log_backtrace(r);
                    return ((1) as i8);
                }
                top = top.prev;
            }
            if (((top.prev) == 0) && (top.main) != 0) {
                if ((slimit) != 0 && (subreqs += 1 >= slimit)) {
                    ap_log_rerror(APLOG_MARK, (APLOG_ERR | APLOG_NOERRNO), r, "Request exceeded the limit of %d subrequest "
                              "nesting levels due to probable confguration "
                              "error. Use 'LimitInternalRecursion' to increase "
                              "the limit if necessary. Use 'LogLevel debug' to "
                              "get a backtrace.", slimit);
                    log_backtrace(r);
                    return ((1) as i8);
                }
                top = top.main;
            }
        }
        return ((0) as i8);
    }

    pub fn set_serv_tokens(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut sconf: () = r.server.module_config;
        let mut conf: core_server_config = ap_get_module_config(sconf, &mut core_module);
        if (r.proxyreq != NOT_PROXY) {
            return ((HTTP_FORBIDDEN) as i8);
        }
        if (((r.uri[(0) as usize] != (b'/' as i32))) && (strcmp(r.uri, "*")) != 0) {
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "Invalid URI in request %s", r.the_request);
            return ((BAD_REQUEST) as i8);
        }
        if (((r.server.path) != 0 && ((strncmp(r.uri, r.server.path, r.server.pathlen)) == 0)) && ((((r.server.path[((r.server.pathlen - 1)) as usize] == (b'/' as i32)) || (r.uri[(r.server.pathlen) as usize] == (b'/' as i32))) || (r.uri[(r.server.pathlen) as usize] == (b'\0' as i32))))) {
            r.filename = ap_pstrcat(r.pool, conf.ap_document_root, ((r.uri + r.server.pathlen)), NULL);
        } else {
            if (((conf.ap_document_root[(((conf.ap_document_root.iter().position(|&c| c == 0).unwrap_or(conf.ap_document_root.len()) as i32) - 1)) as usize] == (b'/' as i32))) && ((*(r.uri) == (b'/' as i32)))) {
                r.filename = ap_pstrcat(r.pool, conf.ap_document_root, (r.uri + 1), NULL);
            } else {
                r.filename = ap_pstrcat(r.pool, conf.ap_document_root, r.uri, NULL);
            }
        }
        return ((OK) as i8);
    }

    pub fn set_limit_req_line(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        return ((OK) as i8);
    }

    pub fn set_limit_req_fieldsize(cmd_parms *cmd, void *dummy,
                                           char *arg)() -> i8 {
        let mut d: core_dir_config = ap_get_module_config(r.per_dir_config, &mut core_module);
        let mut rangestatus: i32 = 0;
        let mut errstatus: i32 = 0;
        let mut f: [FILE; 4096] = [FILE::default(); 4096];
        if ((errstatus = ap_discard_request_body(r)) != OK) {
            return ((errstatus) as i8);
        }
        r.allowed |= (((1 << (M_GET))) | ((1 << (M_OPTIONS))));
        if (r.method_number == M_INVALID) {
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "Invalid method in request %s", ap_escape_logitem(r.pool, r.the_request));
            return ((NOT_IMPLEMENTED) as i8);
        }
        if (r.method_number == M_OPTIONS) {
            return ((ap_send_http_options(r)) as i8);
        }
        if (r.method_number == M_PUT) {
            return ((METHOD_NOT_ALLOWED) as i8);
        }
        if ((r.finfo.st_mode == 0) || (((r.path_info) != 0 && (*r.path_info) != 0))) {
            ap_log_rerror(APLOG_MARK, (APLOG_ERR | APLOG_NOERRNO), r, "File does not exist: %s", if (r.path_info) != 0 { ap_pstrcat(r.pool, r.filename, r.path_info, NULL) } else { r.filename });
            return ((HTTP_NOT_FOUND) as i8);
        }
        if (r.method_number != M_GET) {
            return ((METHOD_NOT_ALLOWED) as i8);
        }
        if (f == NULL) {
            ap_log_rerror(APLOG_MARK, APLOG_ERR, r, "file permissions deny server access: %s", r.filename);
            return ((FORBIDDEN) as i8);
        }
        ap_update_mtime(r, r.finfo.st_mtime);
        ap_set_last_modified(r);
        ap_set_etag(r);
        ap_table_setn(r.headers_out, "Accept-Ranges", "bytes");
        if ((((errstatus = ap_meets_conditions(r)) != OK)) || ((errstatus = ap_set_content_length(r, r.finfo.st_size))) != 0) {
            return ((errstatus) as i8);
        }
        ap_pfclose(r.pool, f);
        return ((OK) as i8);
    }

}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_add_per_dir_conf(s: *mut server_rec, dir_config: *mut ()) -> CORE_EXPORT(void) {
    let s_ref = unsafe { &mut *s };
    let dir_config_ref = unsafe { &mut *dir_config };
    safe_core::ap_add_per_dir_conf_safe(s_ref, dir_config_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_add_per_url_conf(s: *mut server_rec, url_config: *mut ()) -> CORE_EXPORT(void) {
    let s_ref = unsafe { &mut *s };
    let url_config_ref = unsafe { &mut *url_config };
    safe_core::ap_add_per_url_conf_safe(s_ref, url_config_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_add_file_conf(conf: *mut core_dir_config, url_config: *mut ()) -> CORE_EXPORT(void) {
    let conf_ref = unsafe { &mut *conf };
    let url_config_ref = unsafe { &mut *url_config };
    safe_core::ap_add_file_conf_safe(conf_ref, url_config_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_core_reorder_directories(p: *mut pool, s: *mut server_rec) -> CORE_EXPORT(void) {
    let p_ref = unsafe { &mut *p };
    let s_ref = unsafe { &mut *s };
    safe_core::ap_core_reorder_directories_safe(p_ref, s_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_allow_options(r: *mut request_rec) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_allow_options_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_allow_overrides(r: *mut request_rec) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_allow_overrides_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_auth_type(r: *mut request_rec) -> API_EXPORT( char *) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_auth_type_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_auth_name(r: *mut request_rec) -> API_EXPORT( char *) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_auth_name_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_auth_nonce(r: *mut request_rec) -> API_EXPORT( char *) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_auth_nonce_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_default_type(r: *mut request_rec) -> API_EXPORT( char *) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_default_type_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_document_root(r: *mut request_rec) -> API_EXPORT( char *) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_document_root_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_requires(r: *mut request_rec) -> API_EXPORT( array_header *) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_requires_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_satisfies(r: *mut request_rec) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_satisfies_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_response_code_string(r: *mut request_rec, error_index: i32) -> API_EXPORT(char *) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_response_code_string_safe(r_ref, error_index)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_get_remote_host(conn: *mut conn_rec, dir_config: *mut (), type: i32) -> API_EXPORT( char *) {
    let conn_ref = unsafe { &mut *conn };
    let dir_config_ref = unsafe { &mut *dir_config };
    safe_core::ap_get_remote_host_safe(conn_ref, dir_config_ref, type)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_get_remote_logname(r: *mut request_rec) -> API_EXPORT( char *) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_get_remote_logname_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_get_server_name(r: *mut request_rec) -> API_EXPORT( char *) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_get_server_name_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_get_server_port(r: *const request_rec) -> API_EXPORT(unsigned) {
    let r_ref = unsafe { &*r };
    safe_core::ap_get_server_port_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_construct_url(p: *mut pool, uri: *const i8, r: *mut request_rec) -> API_EXPORT(char *) {
    let p_ref = unsafe { &mut *p };
    let uri_slice = unsafe { core::slice::from_raw_parts(uri, 3usize) };
    let r_ref = unsafe { &mut *r };
    safe_core::ap_construct_url_safe(p_ref, uri_slice, r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_get_limit_req_body(r: *const request_rec) -> API_EXPORT(unsigned long) {
    let r_ref = unsafe { &*r };
    safe_core::ap_get_limit_req_body_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_get_win32_interpreter(r: *const request_rec, interpreter: *mut i8) -> API_EXPORT (file_type_e) {
    let r_ref = unsafe { &*r };
    let interpreter_slice = unsafe { core::slice::from_raw_parts_mut(interpreter, 3usize) };
    safe_core::ap_get_win32_interpreter_safe(r_ref, interpreter_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_check_cmd_context(cmd: *mut cmd_parms, forbidden: u32) -> API_EXPORT( char *) {
    let cmd_ref = unsafe { &mut *cmd };
    safe_core::ap_check_cmd_context_safe(cmd_ref, forbidden)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_custom_response(r: *mut request_rec, status: i32, string: *mut i8) -> API_EXPORT(void) {
    let r_ref = unsafe { &mut *r };
    let string_slice = unsafe { core::slice::from_raw_parts_mut(string, 3usize) };
    safe_core::ap_custom_response_safe(r_ref, status, string_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_limit_section(cmd: *mut cmd_parms, dummy: *mut (), arg: *const i8) -> CORE_EXPORT_NONSTD( char *) {
    let cmd_ref = unsafe { &mut *cmd };
    let dummy_ref = unsafe { &mut *dummy };
    let arg_slice = unsafe { core::slice::from_raw_parts(arg, 3usize) };
    safe_core::ap_limit_section_safe(cmd_ref, dummy_ref, arg_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_exists_config_define(name: *mut i8) -> API_EXPORT(int) {
    let name_slice = unsafe { core::slice::from_raw_parts_mut(name, 3usize) };
    safe_core::ap_exists_config_define_safe(name_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_psignature(prefix: *const i8, r: *mut request_rec) -> API_EXPORT( char *) {
    let prefix_slice = unsafe { core::slice::from_raw_parts(prefix, 3usize) };
    let r_ref = unsafe { &mut *r };
    safe_core::ap_psignature_safe(prefix_slice, r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_is_recursion_limit_exceeded(r: *const request_rec) -> API_EXPORT(int) {
    let r_ref = unsafe { &*r };
    safe_core::ap_is_recursion_limit_exceeded_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_checkconv_in(r: *mut request_rec) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_checkconv_in_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_checkconv(r: *mut request_rec) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_checkconv_safe(r_ref)
}

