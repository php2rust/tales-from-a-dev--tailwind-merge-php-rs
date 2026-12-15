# php2rust-tailwind-merge

Private workspace crate (library name `tailwind_merge`): a port of
[tales-from-a-dev/tailwind-merge-php](https://github.com/tales-from-a-dev/tailwind-merge-php)
0.5.1 (`38cc6f8d`), which merges Tailwind CSS class lists and keeps the
last class of each group of conflicting classes. This port is MIT; the
upstream notice (MIT, Sandro Gehri, Tales from a Dev) is in
`LICENSE-UPSTREAM`. Unofficial, not affiliated with or endorsed by the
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

Differences from PHP:

- `ClassMapCompiler::toSource()` is not ported: upstream generates
  `DefaultClassMap.php` with it. This crate reads the same constants from
  `data/default_class_map.json` and the default configuration from
  `data/default_config.json`, both recorded from PHP
  (`scripts/record.sh default-class-map`, `default-config`).
  testDefaultClassMapIsUpToDate compares the compiled map with the
  recorded one; testToSourceRejectsClosures is not applicable.
- The static state of `Config` is per thread, so that Rust tests in
  parallel threads do not share it. The default merger is shared by the
  whole process, as in PHP.
- The cache key fingerprint names a validator closure by its class
  (`fn@<class>::validate`) where PHP names its file and line, and a Rust
  closure by its address. Keys therefore differ from PHP's, and a
  persistent pool shared between processes does not share entries made
  with configurations that hold Rust closures.
- `merge()` returns `Error::Type` for PHP's `\TypeError` and
  `Error::Cache` for an exception of the PSR-16 pool.

The feature tests' data providers are recorded from the upstream test
files (`scripts/record.sh providers` -> `tests/data/providers.json`) and
written out as `rstest` cases.
