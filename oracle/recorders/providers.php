<?php

// The data providers of the upstream tests, as JSON, for the generated
// rstest cases in crates/tailwind-merge/tests: per test file, each test
// method with a #[DataProvider] and its rows ([row key, arguments]).
// PHPUnit is not installed: the recorder declares the two PHPUnit classes
// the test files name, which is all a static provider needs.

declare(strict_types=1);

namespace PHPUnit\Framework {
    abstract class TestCase
    {
    }
}

namespace PHPUnit\Framework\MockObject {
    interface MockObject
    {
    }
}

namespace PHPUnit\Framework\Attributes {
    #[\Attribute(\Attribute::TARGET_METHOD | \Attribute::IS_REPEATABLE)]
    final class DataProvider
    {
        public function __construct(public string $methodName)
        {
        }
    }
}

namespace {
    require '/oracle/vendor/autoload.php';

    $base = 'upstream/tales-from-a-dev/tailwind-merge-php/tests';
    $files = new RecursiveIteratorIterator(new RecursiveDirectoryIterator($base, FilesystemIterator::SKIP_DOTS));
    $paths = [];
    foreach ($files as $file) {
        if (str_ends_with($file->getPathname(), 'Test.php')) {
            $paths[] = $file->getPathname();
        }
    }
    sort($paths);

    $out = [];
    foreach ($paths as $path) {
        $before = get_declared_classes();
        require $path;
        $classes = array_values(array_filter(array_diff(get_declared_classes(), $before), static fn ($c) => str_ends_with($c, 'Test')));
        $reflection = new ReflectionClass($classes[0]);
        $methods = [];
        foreach ($reflection->getMethods() as $method) {
            foreach ($method->getAttributes(PHPUnit\Framework\Attributes\DataProvider::class) as $attribute) {
                $provider = $attribute->newInstance()->methodName;
                $rows = [];
                foreach ($reflection->getMethod($provider)->invoke(null) as $key => $args) {
                    $rows[] = [$key, $args];
                }
                $methods[] = ['method' => $method->getName(), 'provider' => $provider, 'rows' => $rows];
            }
        }
        if ([] !== $methods) {
            $out[substr($path, strlen($base) + 1)] = $methods;
        }
    }

    echo json_encode($out, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_PRETTY_PRINT | JSON_THROW_ON_ERROR), "\n";
}
