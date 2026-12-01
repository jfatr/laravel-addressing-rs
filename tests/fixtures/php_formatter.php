<?php
error_reporting(E_ALL & ~E_DEPRECATED);
// Run from a project whose vendor/ has commerceguys/addressing 1.4:
//     php tests/fixtures/php_formatter.php path/to/vendor/autoload.php > tests/fixtures/php_formatter.json
require $argv[1];
use CommerceGuys\Addressing\Address;
use CommerceGuys\Addressing\AddressFormat\AddressFormatRepository;
use CommerceGuys\Addressing\Country\CountryRepository;
use CommerceGuys\Addressing\Subdivision\SubdivisionRepository;
use CommerceGuys\Addressing\Formatter\DefaultFormatter;
use CommerceGuys\Addressing\Formatter\PostalLabelFormatter;
$afr = new AddressFormatRepository(); $cr = new CountryRepository(); $sr = new SubdivisionRepository();
$f = new DefaultFormatter($afr, $cr, $sr);
$pl = new PostalLabelFormatter($afr, $cr, $sr);
$addresses = [
 'us' => (new Address('US'))->withGivenName('Jane')->withFamilyName('Doe')->withOrganization('Google LLC')->withAddressLine1('1600 Amphitheatre Parkway')->withLocality('Mountain View')->withAdministrativeArea('CA')->withPostalCode('94043'),
 'ca' => (new Address('CA'))->withGivenName('John')->withFamilyName('Smith')->withAddressLine1('111 Wellington Street')->withLocality('Ottawa')->withAdministrativeArea('ON')->withPostalCode('K1A 0A9'),
 'gb' => (new Address('GB'))->withGivenName('Prime')->withFamilyName('Minister')->withAddressLine1('10 Downing Street')->withLocality('London')->withPostalCode('SW1A 2AA'),
 'de' => (new Address('DE'))->withOrganization('Deutscher Bundestag')->withGivenName('Max')->withFamilyName('Mustermann')->withAddressLine1('Platz der Republik 1')->withLocality('Berlin')->withPostalCode('11011'),
 'fr' => (new Address('FR'))->withGivenName('Marie')->withFamilyName('Curie')->withOrganization('Musée du Louvre')->withAddressLine1('Rue de Rivoli')->withLocality('Paris')->withPostalCode('75058')->withSortingCode('CEDEX 01'),
 'es' => (new Address('ES'))->withGivenName('Ana')->withFamilyName('García')->withAddressLine1('Calle de Alcalá, 1')->withLocality('Madrid')->withAdministrativeArea('Madrid')->withPostalCode('28014'),
 'jp' => (new Address('JP'))->withLocale('ja')->withGivenName('太郎')->withFamilyName('山田')->withAddressLine1('千代田1-1')->withLocality('千代田区')->withAdministrativeArea('Tokyo')->withPostalCode('100-8111'),
 'jp_en' => (new Address('JP'))->withGivenName('Taro')->withFamilyName('Yamada')->withAddressLine1('1-1 Chiyoda')->withLocality('Chiyoda-ku')->withAdministrativeArea('Tokyo')->withPostalCode('100-8111'),
 'br' => (new Address('BR'))->withGivenName('João')->withFamilyName('Silva')->withAddressLine1('Praça da Liberdade, 1')->withDependentLocality('Funcionários')->withLocality('Belo Horizonte')->withAdministrativeArea('MG')->withPostalCode('30140-010'),
 'ch' => (new Address('CH'))->withGivenName('Heidi')->withFamilyName('Müller')->withAddressLine1('Bundesplatz 3')->withLocality('Bern')->withPostalCode('3005'),
 'us_name' => (new Address('US'))->withGivenName('Jane')->withFamilyName('Doe')->withAddressLine1('1 Infinite Loop')->withLocality('Cupertino')->withAdministrativeArea('california')->withPostalCode('95014'),
 'ch_no_postal_code' => (new Address('CH'))->withGivenName('Heidi')->withFamilyName('Müller')->withAddressLine1('Bundesplatz 3')->withLocality('Bern'),
 'tab' => (new Address('US'))->withGivenName("Jane\t Doe")->withAddressLine1("12\tMain St")->withLocality('Springfield')->withAdministrativeArea('IL')->withPostalCode('62701'),
 'carriage_return' => (new Address('US'))->withAddressLine1("1 Main St\rSuite 2")->withLocality('Springfield')->withAdministrativeArea('IL')->withPostalCode('62701'),
 'zero' => (new Address('US'))->withGivenName('0')->withFamilyName('Doe')->withAddressLine1('1 Main St')->withAddressLine2('0')->withLocality('Springfield')->withAdministrativeArea('IL')->withPostalCode('62701'),
 'xss' => (new Address('US'))->withGivenName('<b>Jane</b>')->withFamilyName('O\'Brien & Co')->withAddressLine1('1 Main St')->withLocality('Springfield')->withAdministrativeArea('IL')->withPostalCode('62701'),
];
$out = [];
foreach ($addresses as $k => $a) {
  $out[$k] = [
    'text' => $f->format($a, ['html' => false]),
    'text_es' => $f->format($a, ['html' => false, 'locale' => 'es']),
    'html' => $f->format($a),
    'html_bare' => $f->format($a, ['html_attributes' => []]),
    'label_us' => $pl->format($a, ['origin_country' => 'US']),
    'label_fr' => $pl->format($a, ['origin_country' => 'FR', 'locale' => 'fr']),
  ];
}
echo json_encode($out, JSON_PRETTY_PRINT|JSON_UNESCAPED_UNICODE|JSON_UNESCAPED_SLASHES);
