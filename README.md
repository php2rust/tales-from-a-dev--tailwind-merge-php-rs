<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# tales-from-a-dev--tailwind-merge-php-rs

## Purpose

The main purpose of php2rust is to support the migration of applications
built on PHP's Symfony framework to Rust. The long-term goal is to replace
all non-Rust code in those applications while preserving application behavior.

Dependencies are ported as separate projects to keep the code modular,
reduce complexity, and make each component easier to develop and maintain.

**These ports are migration components, not drop-in replacements for PHP
packages.** They provide building blocks for converting applications to Rust;
they are not intended to be installed in an existing PHP application as
package substitutes. Supported behavior is limited to each project's
documented scope.

An unofficial Rust port of
[tales-from-a-dev/tailwind-merge-php](https://github.com/tales-from-a-dev/tailwind-merge-php),
which merges Tailwind CSS class lists and resolves the conflicts between
them. symfony--ux-rs's ux-toolkit crate uses it through the
`tailwind_merge` and `tailwind_classes` Twig filters of
tales-from-a-dev/twig-tailwind-extra. The upstream revision is recorded in
`parity/packages.tsv`; the current scope is in the
[crate README](crates/tailwind-merge/README.md), and the known differences from
PHP are in [docs/differences.md](docs/differences.md). The crate is
`php2rs-tales-from-a-dev-tailwind-merge-php`; the old name forwards to it
(`old-name/`).

Existing Rust crates were checked first: `tailwind_fuse` and `tw_merge`
follow older tailwind-merge (JS) versions and have neither this port's
configuration API (theme, class groups, conflicting groups, prefix, PHP
callables as validators) nor its output for Tailwind CSS v4 class names,
which the ux-toolkit tests compare byte for byte.

## Checks

There is no hosted CI. Run every gate locally, from any directory:

```sh
python scripts/port_check.py
```

It runs `cargo +nightly fmt --check` (rustfmt.toml has nightly-only options),
clippy with `-D warnings` (the workspace has no optional features, so
this covers `--all-features`), `cargo test --workspace --all-features`,
the script tests and the sources, parity and classes checks.
It reuses `dev_check.py full`, which runs the same with
the pinned toolchain's `cargo fmt`. Every check runs even after a
failure; the failures are listed at the end.

Not affiliated with or endorsed by the tailwind-merge-php authors or Tailwind Labs. See LICENSE and LICENSE-UPSTREAM for the licences and copyright notices.
