// SPDX-License-Identifier: AGPL-3.0-only

//! Opérations d'un logiciel de contacts.

use crate::support::{bench, card, Person};
use lyxal_dav::webdav::ContentRead;
use surrealdb::types::Bytes;

const BOOK: &str = r#"<D:mkcol xmlns:D="DAV:" xmlns:C="urn:ietf:params:xml:ns:carddav" xmlns:S="http://calendarserver.org/ns/" xmlns:X="http://exemple.test/"><D:set><D:prop><D:resourcetype><D:collection/><C:addressbook/></D:resourcetype>"#;

async fn make(person: &Person, name: &str, properties: &str) -> crate::support::Reply {
    let body = format!("{BOOK}{properties}</D:prop></D:set></D:mkcol>");
    let xml = [("content-type", "application/xml")];
    person.send("MKCOL", &format!("{name}/"), &xml, &body).await
}

async fn sync(person: &Person, token: &str, limit: Option<u32>) -> crate::support::Reply {
    let limit = limit.map_or(String::new(), |limit| {
        format!("<D:limit><D:nresults>{limit}</D:nresults></D:limit>")
    });
    let body = format!(
        r#"<D:sync-collection xmlns:D="DAV:"><D:sync-token>{token}</D:sync-token><D:sync-level>1</D:sync-level>{limit}<D:prop><D:getetag/></D:prop></D:sync-collection>"#
    );
    let xml = [("content-type", "application/xml"), ("depth", "0")];
    person.send("REPORT", "contacts/", &xml, &body).await
}

fn token(reply: &crate::support::Reply) -> String {
    assert_eq!(reply.status, 207, "{}", reply.body);
    reply
        .between("<d:sync-token>", "</d:sync-token>")
        .to_string()
}

#[tokio::test]
async fn a_card_is_written_read_changed_and_deleted() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    let home = jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    assert!(home
        .body
        .contains("<d:href>/dav/alpha/contacts/jean/contacts/</d:href>"));

    let text = card("rdv-1", "Chantier");
    let made = jean.put("contacts/a.vcf", &text).await;
    let etag = made.header("etag").to_string();
    assert_eq!((made.status, etag.is_empty()), (201, false));
    let read = jean.send("GET", "contacts/a.vcf", &[], "").await;
    assert_eq!((read.status, read.body.as_str()), (200, text.as_str()));
    assert_eq!(read.header("etag"), etag);
    assert_eq!(
        read.header("content-type"),
        "text/vcard; charset=utf-8; version=3.0"
    );
    let head = jean.send("HEAD", "contacts/a.vcf", &[], "").await;
    assert_eq!((head.status, head.body.as_str()), (200, ""));

    // La base ne garde aucun texte en clair
    let stored: Vec<Bytes> = bench
        .values("SELECT VALUE content FROM contacts_body")
        .await;
    let stored = stored[0].clone().into_inner();
    assert!(!stored.windows(8).any(|part| part == b"Chantier"));

    let second = card("rdv-1", "Zélie Durand");
    let changed = jean
        .send("PUT", "contacts/a.vcf", &[("if-match", &etag)], &second)
        .await;
    assert_eq!(changed.status, 204);
    assert_ne!(changed.header("etag"), etag);
    let late = jean
        .send("PUT", "contacts/a.vcf", &[("if-match", &etag)], &text)
        .await;
    assert_eq!(late.status, 412);
    let only_new = jean
        .send("PUT", "contacts/a.vcf", &[("if-none-match", "*")], &text)
        .await;
    assert_eq!(only_new.status, 412);
    let read = jean.send("GET", "contacts/a.vcf", &[], "").await;
    assert_eq!(read.body, second);

    let gone = jean.send("DELETE", "contacts/a.vcf", &[], "").await;
    assert_eq!(gone.status, 204);
    for method in ["GET", "DELETE"] {
        let again = jean.send(method, "contacts/a.vcf", &[], "").await;
        assert_eq!(again.status, 404, "{method}");
    }
}

#[tokio::test]
async fn unusual_names_are_exact_and_long_ones_do_not_exist() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    for (name, uid) in [("a.vcf", "a"), ("%20a.vcf", "b"), ("%20", "c")] {
        let made = jean.put(&format!("contacts/{name}"), &card(uid, uid)).await;
        assert_eq!(made.status, 201, "{name}");
        let read = jean.send("GET", &format!("contacts/{name}"), &[], "").await;
        assert_eq!(read.body, card(uid, uid), "{name}");
    }
    let long = format!("contacts/{}", "n".repeat(300));
    assert_eq!(jean.send("GET", &long, &[], "").await.status, 404);
    assert_eq!(jean.put(&long, &card("d", "d")).await.status, 409);
}

#[tokio::test]
async fn synchronisation_returns_what_changed() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    for name in ["a", "b", "c"] {
        let made = jean
            .put(&format!("contacts/{name}.vcf"), &card(name, name))
            .await;
        assert_eq!(made.status, 201);
    }
    let first = sync(&jean, "", None).await;
    let known = token(&first);
    assert_eq!(first.body.matches("<d:getetag>").count(), 3);

    jean.put("contacts/a.vcf", &card("a", "changé")).await;
    jean.send("DELETE", "contacts/b.vcf", &[], "").await;
    let next = sync(&jean, &known, None).await;
    assert_eq!(
        next.body.matches("<d:response>").count(),
        2,
        "{}",
        next.body
    );
    assert!(next
        .body
        .contains("contacts/b.vcf</d:href><d:status>HTTP/1.1 404"));
    let last = token(&next);
    let empty = sync(&jean, &last, None).await;
    assert_eq!(
        (empty.body.contains("<d:response>"), token(&empty)),
        (false, last)
    );

    // Page par page, une suppression au milieu : rien d'oublié, les absents tus à la première fois
    let page = sync(&jean, "", Some(1)).await;
    assert!(page.body.contains("507"), "{}", page.body);
    let rest = token(&page);
    jean.send("DELETE", "contacts/a.vcf", &[], "").await;
    let page = sync(&jean, &rest, None).await;
    let rest = token(&page);
    let page = sync(&jean, &rest, None).await;
    assert_eq!(token(&sync(&jean, &token(&page), None).await), token(&page));
    let whole = sync(&jean, &known, None).await;
    assert_eq!(token(&whole), token(&page));

    for wrong in ["https://dav.example.test/ns/sync/", "x"] {
        let refused = sync(&jean, &format!("{wrong}-zz-1"), None).await;
        assert_eq!(refused.status, 403);
        assert!(refused.body.contains("valid-sync-token"));
    }
    bench.run("fn::contacts_sync_reset({ limit: 10 });").await;
    let reset = sync(&jean, &known, None).await;
    assert!(reset.body.contains("valid-sync-token"), "{}", reset.body);
}

#[tokio::test]
async fn cards_are_moved_and_copied() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    assert_eq!(make(&jean, "pro", "").await.status, 201);
    jean.put("contacts/a.vcf", &card("a", "A")).await;
    jean.put("contacts/b.vcf", &card("b", "B")).await;
    let to = |address: &str| jean.destination(address);
    let relocate = async |method: &str, from: &str, target: String, overwrite: &str| {
        let headers = [("destination", target.as_str()), ("overwrite", overwrite)];
        jean.send(method, from, &headers, "").await.status
    };

    // Copie dans le même carnet : l'`UID` y est déjà
    let same = relocate("COPY", "contacts/a.vcf", to("contacts/c.vcf"), "T").await;
    assert_eq!(same, 409);
    let copied = relocate("COPY", "contacts/a.vcf", to("pro/a.vcf"), "F").await;
    assert_eq!(copied, 201);
    let again = relocate("COPY", "contacts/a.vcf", to("pro/a.vcf"), "F").await;
    assert_eq!(again, 412);
    let over = relocate("COPY", "contacts/a.vcf", to("pro/a.vcf"), "T").await;
    assert_eq!(over, 204);
    let moved = relocate("MOVE", "contacts/b.vcf", to("pro/b.vcf"), "F").await;
    assert_eq!(moved, 201);
    let read = jean.send("GET", "pro/b.vcf", &[], "").await;
    assert_eq!(read.body, card("b", "B"));
    assert_eq!(
        jean.send("GET", "contacts/b.vcf", &[], "").await.status,
        404
    );
    let lost = relocate("MOVE", "contacts/a.vcf", to("absent/a.vcf"), "T").await;
    assert_eq!(lost, 409);
    let whole = relocate("MOVE", "pro/", to("autre/"), "T").await;
    assert_eq!(whole, 403);

    assert_eq!(jean.send("DELETE", "pro/", &[], "").await.status, 204);
    assert_eq!(jean.send("GET", "pro/b.vcf", &[], "").await.status, 404);
}

#[tokio::test]
async fn a_person_sees_only_their_own_books() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    let marie = bench.person("marie").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    assert_eq!(make(&jean, "secret", "").await.status, 201);
    jean.put("secret/a.vcf", &card("a", "A")).await;
    // Même adresse, chez Marie
    for method in ["GET", "DELETE"] {
        let reply = marie.send(method, "secret/a.vcf", &[], "").await;
        assert_eq!(reply.status, 404);
    }
    let reply = marie.put("secret/a.vcf", &card("a", "A")).await;
    assert_eq!(reply.status, 409);
    // Et l'adresse de Jean, avec le magasin de Marie
    let other = crate::support::path("/dav/alpha/contacts/jean/secret/a.vcf");
    let found = marie
        .store
        .contents(std::slice::from_ref(&other), 1 << 20)
        .await
        .unwrap()
        .pop()
        .unwrap();
    assert!(matches!(found, ContentRead::Absent));
}

#[tokio::test]
async fn a_restored_base_never_lets_an_old_copy_win() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    let first = card("a", "Première version");
    let old = jean.put("contacts/a.vcf", &first).await;
    let old = old.header("etag").to_string();
    let known = token(&sync(&jean, "", None).await);
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("sauvegarde.surql");
    // Sans les accès : leurs clés y seraient masquées, et la base refuserait la sauvegarde
    let export = bench.client.export(&file).with_config().accesses(false);
    export.await.unwrap();

    // Faits après la sauvegarde : perdus, mais les logiciels en gardent la trace
    let lost = [("if-match", old.as_str())];
    let lost = jean
        .send("PUT", "contacts/a.vcf", &lost, &card("a", "Deuxième"))
        .await;
    let lost_tag = lost.header("etag").to_string();
    jean.put("contacts/b.vcf", &card("b", "Après la sauvegarde"))
        .await;
    let lost_token = token(&sync(&jean, &known, None).await);

    let bench = bench.restored(&file).await;
    bench.run("fn::contacts_sync_reset({ limit: 10 });").await;
    let jean = bench.session("jean").await;
    // Le texte de la sauvegarde se déchiffre, sous un autre ETag
    let read = jean.send("GET", "contacts/a.vcf", &[], "").await;
    assert_eq!((read.status, read.body.as_str()), (200, first.as_str()));
    let tag = read.header("etag").to_string();
    assert!(tag != old && tag != lost_tag);
    assert_eq!(
        jean.send("GET", "contacts/b.vcf", &[], "").await.status,
        404
    );
    // Aucune copie d'avant n'écrase ni n'efface sans que la personne le sache
    for stale in [&old, &lost_tag] {
        let headers = [("if-match", stale.as_str())];
        let text = card("a", "Copie du téléphone");
        let refused = jean.send("PUT", "contacts/a.vcf", &headers, &text).await;
        assert_eq!(refused.status, 412);
        let refused = jean.send("DELETE", "contacts/a.vcf", &headers, "").await;
        assert_eq!(refused.status, 412);
    }
    // Aucun jeton d'avant ne vaut : le logiciel relit tout
    for stale in [&known, &lost_token] {
        let refused = sync(&jean, stale, None).await;
        assert_eq!(refused.status, 403);
        assert!(refused.body.contains("valid-sync-token"));
    }
    let whole = sync(&jean, "", None).await;
    assert!(whole.body.contains("contacts/a.vcf") && !whole.body.contains("contacts/b.vcf"));
    // La base restaurée sert comme avant
    let headers = [("if-match", tag.as_str())];
    let changed = jean
        .send("PUT", "contacts/a.vcf", &headers, &card("a", "Suite"))
        .await;
    assert_eq!(changed.status, 204);
    assert_eq!(
        jean.put("contacts/b.vcf", &card("b", "Bis")).await.status,
        201
    );
    let after = sync(&jean, &token(&whole), None).await;
    assert!(after.body.contains("a.vcf") && after.body.contains("b.vcf"));
}

#[tokio::test]
async fn refused_texts_say_why() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    jean.put("contacts/a.vcf", &card("meme", "A")).await;
    // La 4.0 l'écrit avec `urn:uuid:` : c'est le même
    for uid in ["meme", "urn:uuid:meme"] {
        let same = jean.put("contacts/b.vcf", &card(uid, "B")).await;
        assert_eq!(same.status, 409, "{}", same.body);
        let holder =
            "<d:href>/dav/alpha/contacts/jean/contacts/a.vcf</d:href></card:no-uid-conflict>";
        assert!(same.body.contains(holder), "{}", same.body);
    }
    let two = [card("un", "A"), card("deux", "B")].concat();
    let long = card(&"u".repeat(2_000), "A");
    let heavy = card("lourd", &"x".repeat(1024 * 1024));
    for (text, condition) in [
        ("bonjour", "valid-address-data"),
        (&two, "valid-address-data"),
        (&long, "valid-address-data"),
        (&heavy, "max-resource-size"),
    ] {
        let refused = jean.put("contacts/c.vcf", text).await;
        assert_eq!(refused.status, 403, "{condition}");
        assert!(refused.body.contains(condition), "{}", refused.body);
    }
    let calendar = [("content-type", "text/calendar")];
    let refused = jean.send("PUT", "contacts/c.vcf", &calendar, "x").await;
    assert!(refused.body.contains("supported-address-data"));
    assert_eq!(
        jean.put("ailleurs/c.vcf", &card("c", "C")).await.status,
        409
    );
    assert_eq!(jean.put("contacts", &card("c", "C")).await.status, 405);
}

#[tokio::test]
async fn an_imperfect_card_is_repaired_not_lost() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    let without = |version: &str| {
        format!("BEGIN:VCARD\r\nVERSION:{version}\r\nFN:Zoé\r\nN:Zoé;;;;\r\nNOTE:garder\r\nEND:VCARD\r\n")
    };
    for version in ["2.1", "3.0", "4.0"] {
        let address = format!("contacts/{version}.vcf");
        let made = jean.put(&address, &without(version)).await;
        // Texte changé : pas d'ETag, le logiciel relit
        assert_eq!(
            (made.status, made.header("etag")),
            (201, ""),
            "{version} {}",
            made.body
        );
        let read = jean.send("GET", &address, &[], "").await;
        assert!(read.body.contains("\r\nUID:") && read.body.contains("NOTE:garder"));
        assert!(
            read.body.starts_with("BEGIN:VCARD\r\nVERSION:3.0\r\n"),
            "{}",
            read.body
        );
    }
}

#[tokio::test]
async fn the_base_keeps_only_what_a_search_needs() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    let person = card("z", "Zoé").replace("UID:z", "UID:urn:uuid:z").replace(
        "END:",
        "ORG:Lyxal;Chantier\r\nTEL:0102030405\r\nBDAY:1980-01-02\r\nEND:",
    );
    jean.put("contacts/z.vcf", &person).await;
    let group = "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:g\r\nFN:Équipe\r\nN:Équipe;;;;\r\nX-ADDRESSBOOKSERVER-KIND:group\r\nX-ADDRESSBOOKSERVER-MEMBER:urn:uuid:z\r\nEND:VCARD\r\n";
    assert_eq!(jean.put("contacts/g.vcf", group).await.status, 201);
    let found: Vec<String> = bench
        .values("SELECT VALUE [uid, kind, display_name, organization ?? '-', emails.join('+'), members.join('+')].join('|') FROM contacts_card ORDER BY uid")
        .await;
    assert_eq!(
        found,
        [
            "g|group|Équipe|-||z",
            "z|individual|Zoé|Lyxal|z@exemple.test|"
        ]
    );
    let rows: Vec<String> = bench
        .values("SELECT VALUE <string> $this FROM contacts_card")
        .await;
    assert!(rows
        .iter()
        .all(|row| !row.contains("0102030405") && !row.contains("1980")));
}

/// Ce qui se trie et se cherche en clair, écrit par CardDAV comme par l'import d'un fichier.
#[tokio::test]
async fn names_dates_and_kinds_are_kept_in_clear() {
    let bench = bench().await;
    let jean = crate::import::jean(&bench).await;
    let of = |uid: &str, lines: &str| {
        card(uid, "Zoé Petit").replace("END:", &format!("{lines}\r\nEND:"))
    };
    let dated = "REV:2021-01-02T03:04:05Z\r\nCREATED:20200102T030405Z\r\nKIND:org";
    let written = |uid: &str| of(uid, dated).replace("N:Zoé Petit;;;;", "N:Petit;Zoé;;;");
    jean.put("contacts/z.vcf", &written("z")).await;
    crate::import::import(&bench, &jean, crate::import::SKIP, written("i").as_bytes()).await;
    let read = "SELECT VALUE [uid, kind, given ?? '-', surname ?? '-', card_created ?? '-', card_updated ?? '-'].join('|') FROM contacts_card ORDER BY uid";
    let kept = "org|Zoé|Petit|2020-01-02T03:04:05Z|2021-01-02T03:04:05Z";
    let found: Vec<String> = bench.values(read).await;
    assert_eq!(found, [format!("i|{kept}"), format!("z|{kept}")]);
    // Ce que la fiche ne dit plus disparaît
    jean.put("contacts/z.vcf", &card("z", "Zoé")).await;
    let found: Vec<String> = bench.values(read).await;
    assert_eq!(
        found.get(1).map(String::as_str),
        Some("z|individual|-|Zoé|-|-")
    );
}

#[tokio::test]
async fn book_properties_are_kept() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    let made = make(
        &jean,
        "pro",
        r#"<D:displayname>Clients</D:displayname><X:note importance="1">à <X:b>garder</X:b></X:note>"#,
    );
    let made = made.await;
    assert_eq!(made.status, 201, "{}", made.body);
    let ask = r#"<D:propfind xmlns:D="DAV:" xmlns:C="urn:ietf:params:xml:ns:carddav" xmlns:X="http://exemple.test/"><D:prop><D:displayname/><D:supported-report-set/><C:addressbook-description/><C:supported-address-data/><C:supported-collation-set/><C:max-resource-size/><X:note/></D:prop></D:propfind>"#;
    let xml = [("content-type", "application/xml"), ("depth", "0")];
    let read = jean.send("PROPFIND", "pro/", &xml, ask).await;
    for expected in [
        "Clients",
        "garder",
        "importance",
        "<card:addressbook-query/>",
        "<card:addressbook-multiget/>",
        "content-type=\"text/vcard\" version=\"4.0\"",
        "i;unicode-casemap",
        ">1048576<",
    ] {
        assert!(read.body.contains(expected), "{expected} : {}", read.body);
    }
    let change = |set: &str| {
        format!(
            r#"<D:propertyupdate xmlns:D="DAV:" xmlns:C="urn:ietf:params:xml:ns:carddav" xmlns:X="http://exemple.test/">{set}</D:propertyupdate>"#
        )
    };
    let body = change("<D:set><D:prop><C:addressbook-description>Équipe</C:addressbook-description></D:prop></D:set><D:remove><D:prop><X:note/></D:prop></D:remove>");
    let changed = jean.send("PROPPATCH", "pro/", &xml, &body).await;
    assert!(!changed.body.contains("HTTP/1.1 4"), "{}", changed.body);
    let long = "n".repeat(5_000);
    for (wrong, status) in [
        (format!("<D:displayname>{long}</D:displayname>"), "409"),
        (
            "<C:max-resource-size>1</C:max-resource-size>".to_string(),
            "403",
        ),
    ] {
        let set = format!("<D:set><D:prop><C:addressbook-description>Non</C:addressbook-description>{wrong}</D:prop></D:set>");
        let refused = jean.send("PROPPATCH", "pro/", &xml, &change(&set)).await;
        assert!(
            refused.body.contains(status) && refused.body.contains("424"),
            "{}",
            refused.body
        );
    }
    let read = jean.send("PROPFIND", "pro/", &xml, ask).await;
    assert!(read.body.contains("Équipe") && !read.body.contains("garder"));
    assert_eq!(make(&jean, "pro", "").await.status, 405);
    assert_eq!(jean.send("MKCOL", "simple/", &[], "").await.status, 403);
}

#[tokio::test]
async fn the_card_of_the_person_is_remembered() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    assert_eq!(make(&jean, "pro", "").await.status, 201);
    jean.put("contacts/moi.vcf", &card("moi", "Jean")).await;
    jean.put("pro/moi.vcf", &card("moi", "Jean")).await;
    let xml = [("content-type", "application/xml"), ("depth", "0")];
    let spaces = r#"xmlns:D="DAV:" xmlns:S="http://calendarserver.org/ns/""#;
    let set = |address: &str| {
        format!("<D:propertyupdate {spaces}><D:set><D:prop><S:me-card><D:href>/dav/alpha/contacts/jean/{address}</D:href></S:me-card></D:prop></D:set></D:propertyupdate>")
    };
    let ask = format!("<D:propfind {spaces}><D:prop><S:me-card/></D:prop></D:propfind>");
    for address in ["contacts/moi.vcf", "pro/moi.vcf"] {
        let done = jean.send("PROPPATCH", "", &xml, &set(address)).await;
        assert!(done.body.contains("200 OK"), "{}", done.body);
        let read = jean.send("PROPFIND", "", &xml, &ask).await;
        assert_eq!(read.body.matches("moi.vcf").count(), 1, "{}", read.body);
        assert!(read.body.contains(address), "{}", read.body);
    }
    let refused = jean
        .send("PROPPATCH", "", &xml, &set("pro/absent.vcf"))
        .await;
    assert!(refused.body.contains("409"), "{}", refused.body);
    let remove = format!("<D:propertyupdate {spaces}><D:remove><D:prop><S:me-card/></D:prop></D:remove></D:propertyupdate>");
    jean.send("PROPPATCH", "", &xml, &remove).await;
    let read = jean.send("PROPFIND", "", &xml, &ask).await;
    assert!(!read.body.contains("moi.vcf"), "{}", read.body);

    // Deux appareils à la fois : une seule fiche, dans un seul carnet
    let (first, second) = (set("contacts/moi.vcf"), set("pro/moi.vcf"));
    for round in 0..15 {
        jean.send("PROPPATCH", "", &xml, &remove).await;
        let both = tokio::join!(
            jean.send("PROPPATCH", "", &xml, &first),
            jean.send("PROPPATCH", "", &xml, &second)
        );
        assert!(both.0.body.contains("200 OK") && both.1.body.contains("200 OK"));
        let holders: Vec<String> = bench
            .values("SELECT VALUE key FROM contacts_view WHERE properties.any(|$one| string::contains($one.name, 'me-card'))")
            .await;
        assert_eq!(holders.len(), 1, "tour {round} : {holders:?}");
    }
}

#[tokio::test]
async fn a_phone_finds_and_reads_cards() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    for (uid, name) in [("a", "Élodie"), ("b", "Paul"), ("c", "Zoé")] {
        let made = jean
            .put(&format!("contacts/{uid}.vcf"), &card(uid, name))
            .await;
        assert_eq!(made.status, 201);
    }
    let report = async |name: &str, body: &str| {
        let headers = [("content-type", "text/xml"), ("depth", "1")];
        let body = format!("<C:{name} xmlns:D=\"DAV:\" xmlns:C=\"urn:ietf:params:xml:ns:carddav\"><D:prop><D:getetag/><C:address-data version=\"4.0\"/></D:prop>{body}</C:{name}>");
        jean.send("REPORT", "contacts/", &headers, &body).await
    };
    let filter = "<C:filter><C:prop-filter name=\"FN\"><C:text-match>élo</C:text-match></C:prop-filter></C:filter>";
    let found = report("addressbook-query", filter).await;
    assert_eq!(
        found.body.matches("VERSION:4.0").count(),
        1,
        "{}",
        found.body
    );
    assert!(found.body.contains("contacts/a.vcf"));
    let href =
        |name: &str| format!("<D:href>/dav/alpha/contacts/jean/contacts/{name}.vcf</D:href>");
    let found = report(
        "addressbook-multiget",
        &[href("b"), href("x"), href("c")].concat(),
    )
    .await;
    assert_eq!(found.body.matches("BEGIN:VCARD").count(), 2);
    assert_eq!(found.body.matches("404 Not Found").count(), 1);

    // Thunderbird demande les fiches avec la synchronisation
    let whole = r#"<D:sync-collection xmlns:D="DAV:" xmlns:C="urn:ietf:params:xml:ns:carddav"><D:sync-token/><D:sync-level>1</D:sync-level><D:prop><D:getetag/><C:address-data/></D:prop></D:sync-collection>"#;
    let xml = [("content-type", "text/xml"), ("depth", "0")];
    let found = jean.send("REPORT", "contacts/", &xml, whole).await;
    assert_eq!(
        found.body.matches("BEGIN:VCARD").count(),
        3,
        "{}",
        found.body
    );

    let file = jean.send("GET", "contacts/", &[], "").await;
    assert_eq!(
        (file.status, file.body.matches("BEGIN:VCARD").count()),
        (200, 3)
    );
    let paul = bench.person("paul").await;
    let other = paul
        .send("GET", "/dav/alpha/contacts/jean/contacts/", &[], "")
        .await;
    assert_eq!(other.status, 404);
}
