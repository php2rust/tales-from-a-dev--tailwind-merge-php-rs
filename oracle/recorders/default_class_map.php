<?php

// DefaultClassMap::LITERALS and ::VALIDATORS (the class map upstream
// precompiles from Config::getDefaultConfig()) as JSON, for
// crates/tailwind-merge/data: {"literals": [[path, classGroupId], ...],
// "validators": [[path, [[validator short class name, classGroupId], ...]], ...]},
// in PHP's order, every path as a string.

declare(strict_types=1);

require '/oracle/vendor/autoload.php';

use TalesFromADev\TailwindMerge\Support\DefaultClassMap;

$literals = [];
foreach (DefaultClassMap::LITERALS as $path => $classGroupId) {
    $literals[] = [(string) $path, $classGroupId];
}

$validators = [];
foreach (DefaultClassMap::VALIDATORS as $path => $entries) {
    $list = [];
    foreach ($entries as [$validator, $classGroupId]) {
        $list[] = [substr($validator, strrpos($validator, '\\') + 1), $classGroupId];
    }
    $validators[] = [(string) $path, $list];
}

echo json_encode(['literals' => $literals, 'validators' => $validators], \JSON_UNESCAPED_SLASHES | \JSON_UNESCAPED_UNICODE | \JSON_THROW_ON_ERROR), "\n";
