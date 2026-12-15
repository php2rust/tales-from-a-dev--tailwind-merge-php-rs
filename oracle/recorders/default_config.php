<?php

// Config::getDefaultConfig() as JSON, for crates/tailwind-merge/data:
// a list is a JSON array, an array with keys is {"map": [[key, value], ...]}
// (keys and order as PHP has them), a `Validator::validate(...)` closure is
// {"validator": "<short class name>"} and a ThemeGetter is {"theme": "<key>"}.

declare(strict_types=1);

require '/oracle/vendor/autoload.php';

use TalesFromADev\TailwindMerge\Support\Config;
use TalesFromADev\TailwindMerge\Validators\ValidatorInterface;
use TalesFromADev\TailwindMerge\ValueObjects\ThemeGetter;

function describe(mixed $value): mixed
{
    if (is_array($value)) {
        if (array_is_list($value)) {
            return array_map(describe(...), $value);
        }
        $entries = [];
        foreach ($value as $key => $item) {
            $entries[] = [$key, describe($item)];
        }

        return ['map' => $entries];
    }
    if ($value instanceof ThemeGetter) {
        return ['theme' => $value->key];
    }
    if ($value instanceof \Closure) {
        $reflection = new \ReflectionFunction($value);
        $class = $reflection->getClosureScopeClass()?->getName();
        if ('validate' !== $reflection->getName() || null === $class || !is_a($class, ValidatorInterface::class, true)) {
            throw new \LogicException('not a validator closure');
        }

        return ['validator' => substr($class, strrpos($class, '\\') + 1)];
    }
    if (is_object($value)) {
        throw new \LogicException('unexpected object '.$value::class);
    }

    return $value;
}

echo json_encode(describe(Config::getDefaultConfig()), \JSON_UNESCAPED_SLASHES | \JSON_UNESCAPED_UNICODE | \JSON_THROW_ON_ERROR), "\n";
