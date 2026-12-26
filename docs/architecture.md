# Compilation boundaries

1. bap-cli uses clap to parse flags and resolve the invocation directory.
   It owns output streams and exit codes. The core accepts absolute roots.
2. manifest.rs decodes just the version first, then uses strict serde
   structs with TOML spans. The extra pass buys predictable diagnostics
   when future schemas remove required fields. IDs stay in an ordered
   vector. Hash maps only answer identity and duplicate queries.
3. project.rs checks components before reading and resolves a directory
   to one entry. Device and inode identify Unix aliases. Other systems
   use same-file handles. The loader accumulates independent errors in
   order and records each body's original starting line and relative path.
4. lib.rs normalizes plain text and renders in memory. No YAML parser or
   Markdown engine can change the body. Memory use scales with total input
   and output. No partial artifact escapes on a bad input.
5. storage.rs checks destination type, bytes and ownership marker. tempfile
   supplies exclusive sibling creation, cleanup and no-clobber persistence
   for a first build. Updates replace the file atomically. A new inode may
   change permissions. No-op builds skip replacement. Init preflights and
   creates exclusively, with best-effort cleanup on error.

Use a stable local checkout with ordinary atomic filesystem semantics.
Concurrent mutation can race metadata checks or replace a marked file
between inspection and persistence. There is no sandbox, transaction
across files or power-loss durability guarantee.

The same ordered IDs, project strings and normalized bodies produce the
same UTF-8 bytes across locations. This makes diffs meaningful. It says
nothing about instruction quality, downstream model behavior or binary
reproducibility. The bootstrap example composes this repo's own development
guidance. It makes no self-hosting claim.
