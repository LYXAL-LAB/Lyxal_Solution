// SPDX-License-Identifier: AGPL-3.0-only

//! Complétion par l'hôte, au nom d'une personne.

use crate::support::{bench, card};
use lyxal_contacts::{
    models::{CompleteParams, PersonRef, SettingsSetParams},
    ContactsStore,
};

#[tokio::test]
async fn an_address_is_completed_from_contacts_groups_and_the_directory() {
    let bench = bench().await;
    let jean = bench.person("jean").await;
    bench.person("marie").await;
    jean.send("PROPFIND", "", &[("depth", "1")], "").await;
    jean.put("contacts/e.vcf", &card("e", "Élodie Martin"))
        .await;
    let group = "BEGIN:VCARD\r\nVERSION:4.0\r\nKIND:group\r\nUID:g\r\nFN:Martinets\r\nMEMBER:urn:uuid:e\r\nEND:VCARD\r\n";
    assert_eq!(jean.put("contacts/g.vcf", group).await.status, 201);

    let host = ContactsStore::new(bench.client.clone());
    let opened = SettingsSetParams {
        tenant: Some("auth_organization:alpha".to_string()),
        directory: Some(true),
        ..SettingsSetParams::default()
    };
    assert!(host.settings_set(opened).await.unwrap().effective.directory);
    let find = async |search: &str| {
        let params = CompleteParams {
            search: search.to_string(),
            limit: None,
            person: Some(PersonRef {
                identity: "auth_identity:jean".to_string(),
                tenant: "auth_organization:alpha".to_string(),
            }),
        };
        host.complete(params).await.unwrap()
    };
    let found = find("mar").await;
    let shown: Vec<_> = found
        .iter()
        .map(|one| {
            (
                one.source.as_str(),
                one.kind.as_str(),
                one.display_name.as_str(),
            )
        })
        .collect();
    assert_eq!(
        shown,
        [
            ("contact", "individual", "Élodie Martin"),
            ("contact", "group", "Martinets"),
            ("directory", "individual", "")
        ]
    );
    let members = found[1].members.as_ref().unwrap();
    assert_eq!(
        (members.len(), members[0].email.as_str()),
        (1, "e@exemple.test")
    );
    assert_eq!(found[2].emails, ["marie@lyxal.test"]);
}
