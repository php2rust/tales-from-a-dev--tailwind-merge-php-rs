# Differences from PHP

This is the complete list of the known differences between
`php2rs-tales-from-a-dev-tailwind-merge-php` and `tales-from-a-dev/tailwind-merge-php` 0.5.1.
Each one has its reason, and the test that fixes the behaviour of the port.

Review: tests and source compared with the PHP source on 2026-12-26
(`parity/ported-test-audit.tsv`). The recorded data in `crates/*/tests/data` gives the same
results as PHP. In the review, 60,000 more generated class lists with five configurations were
compared with PHP; they are not in the repository. They gave no difference.
Approved by the owner on 2026-12-26.

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | `ClassMapCompiler::toSource()` writes the PHP file `DefaultClassMap.php`. | This function does not exist. The crate reads the same map and the same default configuration from two JSON files that were recorded from PHP. | It makes PHP source code. | `class_map_compiler_test.rs::testDefaultClassMapIsUpToDate` |
| 2 | The static state of `Config` is one for each process. | It is one for each thread. | Rust programs have more than one thread; threads must not change the configuration of each other. | `config_test.rs` |
| 3 | The key of a cache entry has the file and the line of each validator closure of the configuration. | It has the class name of the validator, or the memory address of a Rust closure. So the keys are not those of PHP, and two processes do not share entries of a configuration with Rust closures. | A Rust closure does not know its file and line. | `cache_test.rs` |
| 4 | `merge()` throws a `TypeError`, an exception of the cache or an exception of a validator closure. | It returns `Error::Type`, `Error::Cache` or `Error::Validator`. | Rust has no exceptions. | `generated_test.rs::an_exception_of_a_validator_leaves_merge` |
| 5 | A validator in a configuration can be any PHP callable, for example `['Class', 'method']` or an object with `__invoke()`. | It is a validator of the package or a `Closure`. Other callables are ignored. | A Rust program cannot find a function by its name. | None |
| 6 | A configuration with a value of a wrong type throws a `TypeError` (for example a class group that is not an array). | The value is ignored. | The port does not copy the type errors of PHP function parameters. | None |
| 7 | An empty modifier between others (`a::b:p-1`) gives the warning "Uninitialized string offset 0". The result is correct. | No warning, the same result. | The port gives no PHP warnings. | `generated_test.rs::generated_class_lists_merge_as_in_php` |
| 8 | A class list can have bytes that are not UTF-8. | These bytes become U+FFFD. | Class names are Rust strings. | None |
