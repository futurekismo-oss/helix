; Fold ranges for ssh_client_config.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (bind_interface)
  (no_host_authentication_for_localhost)
  (set_env)
] @fold
