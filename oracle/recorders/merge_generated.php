<?php

// merge_generated.php [CASES] [SEED]: generated class lists and what
// TailwindMerge makes of them, as JSON: [configuration name, class list,
// result]. The classes are made from the literals and validators of the
// default class map, with modifiers, important marks, postfixes, arbitrary
// values and damaged text. tests/feature/generated_test.rs has the same
// configurations.

declare(strict_types=1);

use TalesFromADev\TailwindMerge\Support\Config;
use TalesFromADev\TailwindMerge\Support\DefaultClassMap;
use TalesFromADev\TailwindMerge\TailwindMerge;
use TalesFromADev\TailwindMerge\Validators\IntegerValidator;

require getenv('ORACLE_AUTOLOAD') ?: '/oracle/vendor/autoload.php';

$cases = (int) ($argv[1] ?? 1500);
mt_srand((int) ($argv[2] ?? 1));

function pick(array $list): mixed
{
    return $list[mt_rand(0, count($list) - 1)];
}

function chance(int $percent): bool
{
    return mt_rand(1, 100) <= $percent;
}

$configurations = [
    'default' => [],
    'prefix' => ['prefix' => 'tw'],
    'theme' => ['theme' => ['spacing' => ['big', 'huge-1'], 'color' => ['brand'], 'text' => [['x' => ['', 'y']]]]],
    'groups' => [
        'classGroups' => ['mine' => ['mine', ['mine' => ['a', 'b-c', IntegerValidator::validate(...)]]], 'p' => ['pad'], 'font-size' => [['size' => [Config::fromTheme('text'), 'q']]]],
        'conflictingClassGroups' => ['mine' => ['p', 'm'], 'p' => ['mine']],
        'conflictingClassGroupModifiers' => ['mine' => ['display']],
        'orderSensitiveModifiers' => ['first', '9'],
        'postfixLookupClassGroups' => ['mine'],
        'cacheSize' => 0,
    ],
    'replaced' => ['theme' => [], 'classGroups' => ['display' => ['none'], 'only' => ['only', ['on' => ['', 'ly']]]], 'conflictingClassGroups' => ['only' => ['w']], 'prefix' => ''],
];
$mergers = array_map(static fn (array $configuration) => new TailwindMerge($configuration), $configurations);

$literals = array_map(strval(...), array_keys(DefaultClassMap::LITERALS));
$prefixes = array_values(array_filter(array_map(strval(...), array_keys(DefaultClassMap::VALIDATORS)), static fn ($p) => '' !== $p));
$modifiers = ['hover', 'focus', 'dark', 'md', 'lg', '*', '**', 'before', 'after', 'group-hover/x', 'data-[a=b]', '[&>*]', '[&:hover]', 'supports-[display:grid]', 'max-[10px]', '1', '1.0', '01', '10', '9a', '9e0', '9', 'first', 'first-letter', 'aria-(x:y)', '', 'é', 'tw'];
$values = ['1', '0', '-1', '1.5', '.5', '1e3', '01', '1/2', '1.5/2', '1/0', 'full', 'px', 'auto', 'sm', '2xl', '1.5xl', '10%', '%', 'red-500', 'red-500/50', 'x', 'big', 'huge-1', 'brand', 'a', 'b-c', 'y', 'x-y', '', ' 1', '1 ', 'none', 'screen', 'é', "1\u{a0}"];
$inner = ['10px', '1.5rem', '0', '50%', '10', '1e3', 'red', '#fff', 'rgb(1,2,3)', 'rgba(0,0,0,.5)', 'calc(1px+2px)', 'var(--x)', '--x', '--spacing(2)', 'length:var(--x)', 'color:var(--x)', 'number:var(--x)', 'weight:1', 'percentage:10%', 'position:1px_2px', 'size:1px', 'bg-size:1', 'image:var(--x)', 'url:x', 'url(a:b/c)', 'linear-gradient(1)', 'repeating-conic-gradient(1)', 'shadow:x', '0_1px_2px_red', 'inset_0_1px_red', '-1px_-.5em', 'family-name:x', '0:x', ':x', 'é:x', 'length:', '&', 'a]b', 'a[b]c', 'a(b)c', 'a/b', '', 'LENGTH:1', 'min(1px)', '1vw', '1svh', '1cqmin', '1Q', 'color-mix(in_srgb,red)', 'light-dark(a,b)', "a\u{a0}b"];
$noise = ['-', ':', '/', '[', ']', '(', ')', '!', '@container', '@container/x', '@container-size/x', '@container-normal/x', '@container-size/', 'foo', 'bar-1', 'group', 'peer/x', '0', '1', '[a:b]', '[--x:1]', '[0:x]', '[:x]', '[x]', '[color:red]', '[mask-type:luminance]', '[mask-type:alpha]', 'mine', 'mine-a', 'mine-3', 'mine-x', 'mine/x', 'pad', 'size-q', 'only', 'on', 'on-ly', 'é', '🙂', "\u{85}", "\0"];
$spaces = [' ', ' ', ' ', ' ', ' ', "\n", "\t", '  ', "\r\n", "\f", "\v", "\u{a0}", "\0"];

$class = static function () use ($literals, $prefixes, $modifiers, $values, $inner, $noise): string {
    $kind = mt_rand(1, 100);
    if ($kind <= 40) {
        $base = pick($literals);
    } elseif ($kind <= 65) {
        $base = pick($prefixes).pick($values);
    } elseif ($kind <= 88) {
        $value = pick($inner);
        $base = pick($prefixes).(chance(70) ? '['.$value.']' : '('.$value.')');
    } else {
        $base = pick($noise);
    }
    if (chance(8)) {
        $base = '-'.$base;
    }
    if (chance(12)) {
        $base .= '/'.(chance(50) ? pick($values) : '['.pick($inner).']');
    }
    if (chance(15)) {
        $base = chance(50) ? '!'.$base : $base.'!';
    }
    for ($i = chance(35) ? mt_rand(1, 4) : 0; $i > 0; --$i) {
        $base = pick($modifiers).':'.$base;
    }
    if (chance(3)) {
        $base = substr_replace($base, pick(['[', ']', '(', ')', ':', '/', '!', '-']), mt_rand(0, strlen($base)), mt_rand(0, 1));
        $base = mb_scrub($base);
    }

    return $base;
};

$out = [];
for ($case = 0; $case < $cases; ++$case) {
    $name = pick(array_keys($configurations));
    $list = '';
    // Few prefixes in one list, so that classes conflict.
    $pool = [];
    for ($i = mt_rand(1, 6); $i > 0; --$i) {
        $pool[] = $class();
    }
    for ($i = mt_rand(1, 14); $i > 0; --$i) {
        $one = chance(60) ? pick($pool) : $class();
        if (chance(30)) {
            $one = preg_replace('/-[^-]*$/', '-'.str_replace(['\\', '$'], '', pick($values)), $one) ?? $one;
        }
        if ('prefix' === $name && chance(85)) {
            $one = 'tw:'.$one;
        }
        $list .= $one.pick($spaces);
    }
    $out[] = [$name, $list, $mergers[$name]->merge($list)];
}

echo "[\n", implode(",\n", array_map(static fn (array $case) => json_encode($case, JSON_THROW_ON_ERROR), $out)), "\n]\n";
