# Data licenses

The files in this directory are exported by `scripts/export-data.php` from
[commerceguys/addressing](https://github.com/commerceguys/addressing) v1.4.2, the library
galahad/laravel-addressing 4.x wraps. They are not covered by this crate's own license.

| Files | Source | License |
|---|---|---|
| `country_names/*.json`, `countries.json`, `locales.json` | [Unicode CLDR](https://cldr.unicode.org/), via commerceguys/addressing | [Unicode License v3](https://www.unicode.org/license.txt) |
| `address_formats.json`, `subdivisions/*.json` | [Google libaddressinput](https://github.com/google/libaddressinput) address metadata, with commerceguys' corrections (`resources/library_customizations.php`) | [Apache License 2.0](https://www.apache.org/licenses/LICENSE-2.0) (libaddressinput); [MIT](#commerceguysaddressing) (commerceguys' processing and corrections) |

The export only restructures the data (one nested subdivision tree per country instead of one
file per level, address formats merged with commerceguys' generic definition); it doesn't change
any value.

## commerceguys/addressing

```text
The MIT License (MIT)

Copyright (c) 2014-2019 Bojan Zivanovic and contributors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
