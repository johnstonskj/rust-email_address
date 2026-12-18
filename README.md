# Crate email_address

A Rust crate providing an implementation of an RFC-compliant `EmailAddress`
newtype.

[![Apache-2.0 License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](https://opensource.org/licenses/Apache-2.0)
[![MIT License](https://img.shields.io/badge/license-mit-118811.svg)](https://opensource.org/license/mit)
![maintenance-status](https://img.shields.io/badge/maintenance-passively--maintained-yellowgreen.svg)
[![crates.io](https://img.shields.io/crates/v/email_address.svg)](https://crates.io/crates/email_address)
[![GitHub stars](https://img.shields.io/github/stars/johnstonskj/rust-email_address.svg)](https://github.com/johnstonskj/rust-email_address/stargazers)

[![Rust Workflow](https://github.com/johnstonskj/rust-email_address/actions/workflows/rust.yml/badge.svg)](<https://github.com/johnstonskj/rust-email_address/actions/workflows/rust.yml>)
[![Security Audit Workflow](https://github.com/johnstonskj/rust-email_address/actions/workflows/security-audit.yml/badge.svg)](<https://github.com/johnstonskj/rust-email_address/actions/workflows/security-audit.yml>)
[![Coverage Status](https://codecov.io/github/johnstonskj/rust-email_address/graph/badge.svg?token=1HGN6M4KIT)](<https://codecov.io/github/johnstonskj/rust-email_address>)
[![docs.rs](https://docs.rs/xml_dom/badge.svg)](https://docs.rs/email_address)

Primarily for validation, the `EmailAddress` type is constructed with
`FromStr::from_str` which will raise any parsing errors. Prior to constructions
the functions `is_valid`, `is_valid_local_part`, and `is_valid_domain` may also
be used to test for validity without constructing an instance.

## Status

Currently, it supports all the RFC ASCII and UTF-8 character set rules as well
as quoted and unquoted local parts but does not yet support all the productions
required for SMTP headers; folding whitespace, comments, etc.

## Example

```rust
use email_address::*;

assert!(EmailAddress::is_valid("user.name+tag+sorting@example.com"));

assert_eq!(
    EmailAddress::from_str("Abc.example.com"),
    Error::MissingSeparator.into()
);
```

## Specifications

1. RFC 1123: [_Requirements for Internet Hosts -- Application and Support_](https://tools.ietf.org/html/rfc1123),
   IETF,Oct 1989.
1. RFC 3629: [_UTF-8, a transformation format of ISO 10646_](https://tools.ietf.org/html/rfc3629),
   IETF, Nov 2003.
1. RFC 3696: [_Application Techniques for Checking and Transformation of
   Names_](https://tools.ietf.org/html/rfc3696), IETF, Feb 2004.
1. RFC 4291 [_IP Version 6 Addressing Architecture_](https://tools.ietf.org/html/rfc4291),
   IETF, Feb 2006.
1. RFC 5234: [_Augmented BNF for Syntax Specifications: ABNF_](https://tools.ietf.org/html/rfc5234),
   IETF, Jan 2008.
1. RFC 5321: [_Simple Mail Transfer Protocol_](https://tools.ietf.org/html/rfc5321),
   IETF, Oct 2008.
1. RFC 5322: [_Internet Message Format_](https://tools.ietf.org/html/rfc5322), I
   ETF, Oct 2008.
1. RFC 5890: [_Internationalized Domain Names for Applications (IDNA): Definitions
   and Document Framework_](https://tools.ietf.org/html/rfc5890), IETF, Aug 2010.
1. RFC 6531: [_SMTP Extension for Internationalized Email_](https://tools.ietf.org/html/rfc6531),
   IETF, Feb 2012
1. RFC 6532: [_Internationalized Email Headers_](https://tools.ietf.org/html/rfc6532),
   IETF, Feb 2012.

## Features

* **std** (_enabled by default_) — enables usage of the standard library,
  generally unnecessary.
* **serde_support** (_enabled by default_) — enables serialization and
  deserialization support
  via the [serde](https://crates.io/crates/serde) crate.
* **sqlx_support** — enables support for the [sqlx](https://crates.io/crates/sqlx)
  crate. For legacy reasons this feature is also named `sqlx`.
* **sqlx_postgres** — enables support for the PostgreSQL backend of the
  [sqlx](https://crates.io/crates/sqlx) crate.
* **diesel_support** — enables support for the
  [diesel](https://crates.io/crates/diesel) crate, so `EmailAddress` can be used
  for `Text` columns and validates the values it reads.
* **utoipa_support** — enables support for the
  [utoipa](https://crates.io/crates/utoipa) crate, thereby allowing type-safe
  generation of OpenAPI documentation for the `EmailAddress` type.
* **zeroize_support** — enables support for the
  [zeroize](https://crates.io/crates/zeroize) crate, which allows securely
  zeroing sensitive data from memory, for example when an email address is
  dropped.

## License(s)

The contents of this repository are made available under the following
licenses:

### Apache-2.0

> ```text
> Copyright 2025 Simon Johnston <johnstonskj@gmail.com>
> 
> Licensed under the Apache License, Version 2.0 (the "License");
> you may not use this file except in compliance with the License.
> You may obtain a copy of the License at
> 
>     http://www.apache.org/licenses/LICENSE-2.0
> 
> Unless required by applicable law or agreed to in writing, software
> distributed under the License is distributed on an "AS IS" BASIS,
> WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
> See the License for the specific language governing permissions and
> limitations under the License.
> ```

See the enclosed file [LICENSE-Apache](./LICENSE-Apache).

### MIT

> ```text
> Copyright 2025 Simon Johnston <johnstonskj@gmail.com>
> 
> Permission is hereby granted, free of charge, to any person obtaining a copy
> of this software and associated documentation files (the “Software”), to deal
> in the Software without restriction, including without limitation the rights to
> use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of
> the Software, and to permit persons to whom the Software is furnished to do so,
> subject to the following conditions:
> 
> The above copyright notice and this permission notice shall be included in all
> copies or substantial portions of the Software.
> 
> THE SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED,
> INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
> PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
> HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
> OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE
> SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
> ```

See the enclosed file [LICENSE-MIT](./LICENSE-MIT).

### Contributions

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall
be dual licensed as above, without any additional terms or conditions.

## Changes

### Version 0.3.1

* Fix: added a package `includes` list in `Cargo.toml` to filter out development
  files, explicitly `mise.toml` as noted in bug
  [#66](https://github.com/johnstonskj/rust-email_address/issues/66).

### Version 0.3.0

* **Breaking**: domain literals must now contain a valid IPv4 or IPv6 address (the
  RFC 5321 `IPv6:` tag is optional), otherwise `Error::InvalidIPAddress` is returned.
  Previously any `dtext` content, such as `[127.0.0.256]`, was accepted.
* **Breaking**: ASCII characters in domain labels are now restricted to letters, digits,
  and hyphen (RFC 1034 / RFC 5321 `Ldh-str`); characters such as `_` now return
  `Error::InvalidCharacter`. Non-ASCII characters are still allowed for IDN labels.
* The package now inherits the `[workspace.lints]` configuration.
* Added test cases from the `validator` crate (#16).

### Version 0.2.10

* Merged pull requests:
  * #36/57 no_std support
  * #40 bump Rust edition number
  * #44 long local part support
  * #46 zeroization support
  * #47 utoipa support
  * #53 display like text in quoted local parts

### Version 0.2.9

* Fixed bug [#21](https://github.com/johnstonskj/rust-email_address/issues/21):
  Invalid Unicode characters accepted.

### Version 0.2.8

* Fixed bug [#29](https://github.com/johnstonskj/rust-email_address/issues/29):
  Put back implementation of `Eq`.

### Version 0.2.7

* Feature: added builder functions to the `Option` type.
* Documentation: added examples to the `Option` type documentation.

### Version 0.2.6

* Fix: merge issues.

### Version 0.2.5

* Feature: Pull Request #15 -- Potential enhancement to add any free-text as
  display name.
* Feature: Pull Request #17 -- Check for non-alphanumeric character starting or
  ending domain parts.
* Feature: Pull Request #18 -- Error with `SubDomainEmpty` when empty instead of
  `InvalidCharacter`.
* Feature: Pull Request #19 -- Allow configuring minimum number of subdomains.
* Feature: Pull Request #20 -- Add option to disallow domain literals.
* Feature: Pull Request #22 -- Handle a single quote in local part of email

Thanks to [ghandic](https://github.com/ghandic),
[blaine-arcjet](https://github.com/blaine-arcjet),
[Thomasdezeeuw](https://github.com/Thomasdezeeuw).

### Version 0.2.4

* Fixed bug [#11](https://github.com/johnstonskj/rust-email_address/issues/11):
  1. Add manual implementation of `PartialEq` with case insensitive comparison
     for the domain part.
  2. Add manual implementation of `Hash`, because above.
* Change signature for `new_unchecked` to be more flexible.
* Add `as_str` helper method.

### Version 0.2.3

* Added new `EmailAddress::new_unchecked` function ([Sören Meier](https://github.com/soerenmeier)).

### Version 0.2.2

* Removed manual `Send` and `Sync` implementation, and fixed documentation bug
  ([Sören Meier](https://github.com/soerenmeier)).

### Version 0.2.1

* Added `From<EmailAddress>` for `String`.
* Added `AsRef<str` for `EmailAddress`.
* Added `local_part` and `domain` accessors.
* More unit tests, especially for the list above.
* Added more conditions to the warning and deny list.
* Fixed some Clippy warnings.
* Fixed a bug in encoding the mailto URI scheme.

### Version 0.2.0

* Added UTF-8 support.
* Added more test cases, fixing defects in parsing.
* Method `to_uri` now supports URI encoding the address as a part of the URI.
* Added `is_valid_local_part` and `is_valid_domain` methods.

### Version 0.1.0

* Basic type implementation and structure based on RFC 5322.
* See TODO.

## TODO

1. Support comments.
1. Support line-feed and whitespace rules.
1. Does not parse _into_ `domain-literal` values, only does surface syntax check.
