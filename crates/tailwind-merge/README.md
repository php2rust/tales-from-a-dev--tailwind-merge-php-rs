<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-tales-from-a-dev-tailwind-merge-php

Private workspace crate (library name `php2rs_tales_from_a_dev_tailwind_merge_php`): a port of
[tales-from-a-dev/tailwind-merge-php](https://github.com/tales-from-a-dev/tailwind-merge-php)
0.5.1 (`38cc6f8d`), which merges Tailwind CSS class lists and keeps the
last class of each group of conflicting classes. This port is MIT; the
upstream notice (MIT, Sandro Gehri, Tales from a Dev) is in
[LICENSE-UPSTREAM](https://github.com/php2rust/tales-from-a-dev--tailwind-merge-php-rs/blob/main/LICENSE-UPSTREAM). Unofficial, not affiliated with or endorsed by the
upstream authors or Tailwind Labs.

Each PHP file ported adds a row here; nothing outside this table is
claimed. The per-test status is in
`parity/tales-from-a-dev/tailwind-merge-php.tsv` (117 of 118 ported, 1
not applicable).

| Contract | Source | Evidence |
|---|---|---|
| Validators: arbitrary values and variables with their labels, fractions, integers, numbers, lengths, percents, T-shirt sizes, named container queries, shadows, images, positions, sizes, family names, weights | `Validators/*` | the 25 validator tests (all) |
| Class map: the trie of class parts, theme getters, the compiled map (literals and validators by prefix), the precompiled default map | `Support/ClassMap.php`, `Support/ClassMapCompiler.php` (`compile`), `Support/DefaultClassMap.php`, `ValueObjects/*` | ClassMapTest, ClassMapCompilerTest (3 of 4), UpstreamClassMapTest (all) |
| Configuration: the default configuration, the additional configuration merged into it (lists concatenate, maps merge, scalars replace), the memo, `reset`, `fromTheme` | `Support/Config.php` | ConfigTest, DefaultConfigTest (all) |
| Merging: class name parsing (modifiers, important modifier, postfix, prefix), modifier sorting, class group lookup and conflicts, the bounded memos | `Support/ClassNameParser.php`, `Support/SortModifiers.php`, `Support/ClassGroupUtils.php`, `Support/ClassListMerger.php` | ClassListMergerTest and the 24 feature tests (all), the 3 corpus files of real class lists |
| `TailwindMerge`: nested argument lists, `Stringable` arguments and the `TypeError` text, the in-memory LRU cache, an injected PSR-16 pool (one `get` per lookup, keys scoped by a configuration fingerprint) | `TailwindMerge.php`, `TailwindMergeInterface.php`, `Support/LruCache.php` | TailwindMergeTest, CacheTest, LruCacheTest (all) |

## Differences

See [docs/differences.md](https://github.com/php2rust/tales-from-a-dev--tailwind-merge-php-rs/blob/main/docs/differences.md).

## Tests

The feature tests' data providers are recorded from the upstream test
files (`scripts/record.sh providers` -> `tests/data/providers.json`) and
written out as `rstest` cases.
`tests/data/merge_generated.json` has 1,500 generated class lists with five
configurations and the results of PHP (`scripts/record.sh merge-generated`).
