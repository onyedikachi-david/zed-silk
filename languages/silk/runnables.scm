; Runnable entry point: a `main` function, with or without `pub`/`effect`.
; `silk.toml` pins the toolchain, so running from the package root is enough.
((function_declaration
  name: (_) @run
  body: _) @_silk_main
  (#eq? @run "main")
  (#set! tag silk-run))
