<?php

/**
 * Regenerates `data/` and `src/data/embedded.rs` from a checkout of commerceguys/addressing.
 *
 *     php scripts/export-data.php path/to/commerceguys/addressing [version]
 *
 * The data is CLDR (country names) and Google's libaddressinput (address formats and
 * subdivisions), as curated by commerceguys/addressing. See data/LICENSE.md.
 *
 * The script only reads the library's PHP source and JSON resources; it doesn't need Composer.
 */

if ($argc < 2 || $argc > 3) {
    fwrite(STDERR, "usage: php scripts/export-data.php path/to/commerceguys/addressing [version]\n");
    exit(1);
}

error_reporting(E_ALL & ~E_DEPRECATED);

$library = rtrim($argv[1], '/');
$root = dirname(__DIR__);

spl_autoload_register(function (string $class) use ($library) {
    $prefix = 'CommerceGuys\\Addressing\\';
    if (strncmp($class, $prefix, strlen($prefix)) === 0) {
        $file = $library . '/src/' . str_replace('\\', '/', substr($class, strlen($prefix))) . '.php';
        if (is_file($file)) {
            require $file;
        }
    }
});

use CommerceGuys\Addressing\AddressFormat\AddressFormatRepository;
use CommerceGuys\Addressing\Locale;

$version = $argv[2] ?? json_decode(file_get_contents($library . '/composer.json'), true)['version'] ?? null;

function write_json(string $path, $value): void
{
    @mkdir(dirname($path), 0777, true);
    file_put_contents($path, json_encode($value, JSON_PRETTY_PRINT | JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES) . "\n");
}

function private_value(string $class, string $member, $object = null)
{
    $reflection = new ReflectionClass($class);
    if ($reflection->hasMethod($member)) {
        return $reflection->getMethod($member)->invoke($object ?? $reflection->newInstance());
    }
    return $reflection->getProperty($member)->getValue($object);
}

// Countries: ISO 3166-1 alpha-3, numeric and currency codes.
$base = private_value('CommerceGuys\Addressing\Country\CountryRepository', 'getBaseDefinitions');
$countries = [];
foreach ($base as $code => [$alpha3, $numeric, $currency]) {
    $countries[$code] = array_filter([
        'three_letter_code' => $alpha3,
        'numeric_code' => $numeric,
        'currency_code' => $currency,
    ], fn ($value) => $value !== null);
}
write_json("$root/data/countries.json", $countries);

// Localized country names (CLDR), one file per available locale.
$locales = private_value('CommerceGuys\Addressing\Country\CountryRepository', 'availableLocales', new CommerceGuys\Addressing\Country\CountryRepository());
@mkdir("$root/data/country_names", 0777, true);
array_map('unlink', glob("$root/data/country_names/*.json"));
foreach ($locales as $locale) {
    copy("$library/resources/country/$locale.json", "$root/data/country_names/$locale.json");
}

// Locale parents and aliases, for resolving `es-MX` → `es-419` → `es` and the like.
write_json("$root/data/locales.json", [
    'available' => $locales,
    'parents' => private_value(Locale::class, 'parents'),
    'aliases' => private_value(Locale::class, 'aliases'),
]);

// Address formats, already merged with the generic definition, for every country.
$formats = [];
$repository = new AddressFormatRepository();
foreach (array_keys($base) as $code) {
    $format = $repository->get($code);
    $formats[$code] = array_filter([
        'locale' => $format->getLocale(),
        'format' => $format->getFormat(),
        'local_format' => $format->getLocalFormat(),
        'required_fields' => $format->getRequiredFields(),
        'uppercase_fields' => $format->getUppercaseFields(),
        'administrative_area_type' => $format->getAdministrativeAreaType(),
        'locality_type' => $format->getLocalityType(),
        'dependent_locality_type' => $format->getDependentLocalityType(),
        'postal_code_type' => $format->getPostalCodeType(),
        'postal_code_pattern' => $format->getPostalCodePattern(),
        'postal_code_prefix' => $format->getPostalCodePrefix(),
        'subdivision_depth' => $format->getSubdivisionDepth(),
    ], fn ($value) => $value !== null && $value !== []);
}
write_json("$root/data/address_formats.json", $formats);

// Subdivisions: commerceguys stores each level in a file named after a hash of its parents.
// Export one nested tree per country instead.
function group_name(array $parents): string
{
    $country = array_shift($parents);
    $group = strtoupper($country);
    if ($parents) {
        $group .= str_repeat('-', count($parents)) . hash('tiger128,3', implode('-', $parents));
    }
    return $group;
}

function load_group(string $library, array $parents): ?array
{
    $file = "$library/resources/subdivision/" . group_name($parents) . '.json';
    if (!is_file($file)) {
        return null;
    }
    $definitions = json_decode(file_get_contents($file), true);
    $items = [];
    foreach ($definitions['subdivisions'] as $code => $definition) {
        $item = ['code' => (string) $code];
        foreach (['local_code', 'name', 'local_name', 'iso_code', 'postal_code_pattern', 'postal_code_pattern_type'] as $key) {
            if (isset($definition[$key])) {
                $item[$key] = $definition[$key];
            }
        }
        if (!empty($definition['has_children'])) {
            $children = load_group($library, array_merge($parents, [(string) $code]));
            if ($children === null) {
                throw new RuntimeException('Missing children of ' . implode('/', $parents) . "/$code");
            }
            $item['children'] = $children;
        }
        $items[] = $item;
    }
    return array_filter(['locale' => $definitions['locale'] ?? null, 'subdivisions' => $items], fn ($v) => $v !== null);
}

@mkdir("$root/data/subdivisions", 0777, true);
array_map('unlink', glob("$root/data/subdivisions/*.json"));
$subdivisionCountries = [];
$codes = array_keys($base);
sort($codes, SORT_STRING);
foreach ($codes as $code) {
    if ($formats[$code]['subdivision_depth'] ?? 0) {
        $group = load_group($library, [$code]);
        if ($group !== null) {
            write_json("$root/data/subdivisions/$code.json", $group);
            $subdivisionCountries[] = $code;
        }
    }
}

// The Rust index of the embedded files.
$rust = "// @generated by scripts/export-data.php from commerceguys/addressing" . ($version ? " $version" : '') . ". Do not edit.\n\n";
$rust .= "/// Country names by locale, as `(locale, json)`, sorted by locale.\n";
$rust .= "pub(crate) static COUNTRY_NAMES: &[(&str, &str)] = &[\n";
$sorted = $locales;
sort($sorted, SORT_STRING);
foreach ($sorted as $locale) {
    $rust .= "    (\"$locale\", include_str!(\"../../data/country_names/$locale.json\")),\n";
}
$rust .= "];\n\n";
$rust .= "/// Subdivision trees by country code, as `(country, json)`, sorted by country code.\n";
$rust .= "pub(crate) static SUBDIVISIONS: &[(&str, &str)] = &[\n";
foreach ($subdivisionCountries as $code) {
    $rust .= "    (\"$code\", include_str!(\"../../data/subdivisions/$code.json\")),\n";
}
$rust .= "];\n";
@mkdir("$root/src/data", 0777, true);
file_put_contents("$root/src/data/embedded.rs", $rust);
// Format it as `cargo fmt` would, so `scripts/check` passes on the generated file.
passthru('rustfmt --edition 2024 ' . escapeshellarg("$root/src/data/embedded.rs"), $status);
if ($status !== 0) {
    fwrite(STDERR, "rustfmt failed on src/data/embedded.rs (status $status); is the Rust toolchain installed?\n");
    exit(1);
}

fwrite(STDOUT, sprintf(
    "Exported %d countries, %d locales, %d subdivision trees.\n",
    count($countries),
    count($locales),
    count($subdivisionCountries)
));
