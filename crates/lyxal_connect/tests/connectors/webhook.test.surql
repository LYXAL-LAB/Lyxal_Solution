-- lyxal-test: assertions
-- Connecteur webhook (webhook entrant générique) : réception seule, sans opération ni service à
-- appeler ; deux déclencheurs manuels (signature HMAC-SHA256 horodatée, jeton partagé) ; données
-- lues sous l'identité sans droits des fonctions de connecteurs. La réception elle-même est
-- essayée en Rust (tests/it/webhook.rs).
-- connecteurs: webhook
--
-- identité runner: { "id": "connect_runner:runner" }

-- test: données : réception seule, déclencheurs signés ou à jeton, identifiant et type lus dans les en-têtes
-- en tant que: runner
{
    LET $pkg = fn::test_connector_webhook();
    LET $data = object::extend($pkg.header, { operations: $pkg.operations });
    RETURN $data.id = "webhook" AND $data.destination = "none" AND $data.operations == [] AND $data.base_url IS NONE
        AND $data.auth == [{ kind: "none", apply: "none" }]
        AND $data.triggers.id == ["received", "received_token"]
        AND $data.triggers[0].verification = "hmac"
        AND $data.triggers[0].signature == { header: "x-lyxal-signature", prefix: "sha256=", timestamp_header: "x-lyxal-timestamp", content: "timestamp.body" }
        AND $data.triggers[1].verification = "shared_token" AND $data.triggers[1].signature == { header: "x-lyxal-token" }
        AND array::all($data.triggers, |$t| $t.kind = "webhook_manual" AND $t.event_id_headers == ["x-lyxal-event-id"] AND $t.event_type_header = "x-lyxal-event-type");
};
