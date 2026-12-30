// SPDX-License-Identifier: AGPL-3.0-only

//! Requête quelconque : aucun arrêt, bornes tenues, adresses relues à l'identique. Le premier octet
//! choisit entre un corps et un en-tête.
#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_dav::webdav::{
    parse_mkcol, parse_propfind, parse_proppatch, parse_report, DavHeaders, DavLimits, Report,
    ResourcePath,
};

const HEADERS: [&str; 8] = [
    "depth",
    "destination",
    "if",
    "if-match",
    "if-none-match",
    "if-schedule-tag-match",
    "overwrite",
    "prefer",
];

fuzz_target!(|data: &[u8]| {
    let Some((&choice, body)) = data.split_first() else {
        return;
    };
    if let Some(name) = HEADERS.get(usize::from(choice)) {
        let _ = DavHeaders::read([(*name, body)], "dav.example.org");
        let path = std::str::from_utf8(body).map(ResourcePath::parse);
        if let Ok(Ok(path)) = path {
            assert_eq!(ResourcePath::parse(&path.to_string()), Ok(path));
        }
        return;
    }
    let limits = DavLimits::default();
    let _ = parse_propfind(body, &limits);
    let _ = parse_proppatch(body, &limits);
    let _ = parse_mkcol(body, &limits);
    if let Ok(Report::CalendarMultiget(multiget)) = parse_report(body, &limits) {
        assert!(!multiget.addresses.is_empty());
    }
});
