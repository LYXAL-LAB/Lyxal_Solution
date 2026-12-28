# Plan AG14 — registre des utilisateurs de la clé « fichiers »

Validé par le CTO le 2026-12-28 (délégation). Supprimé une fois fusionné (`AGENTS.md` §0.3).

## Défaut corrigé

La clé « fichiers » d'une organisation scelle les clés des fichiers (`lyxal_storage`), les clés de
recherche des comptes et la clé de hachage de l'anti-spam (`lyxal_mail`), bientôt les agendas
(`lyxal_calendar`). Après une rotation, l'ancienne clé était détruite sur le seul avis du nettoyage de
`lyxal_storage` : les enveloppes des autres modules seraient devenues illisibles.

## Solution

1. **Registre** `secrets_key_user` (une ligne par module, clé = nom du module), rempli par le seed
   de chaque module utilisateur avec `fn::secrets_key_user_declare({ module })` (rejouable).
2. **Aucun usage non déclaré** : `FileKeys::new(store, master, module)` porte le nom du module ;
   `fn::secrets_tenant_key_ring` refuse un module absent du registre (`SECRETS_KEY_USER_UNKNOWN`).
3. **Libération** : `fn::secrets_tenant_key_release({ key_id, module })` note le module dans
   `secrets_tenant_key.released_by` ; la clé est détruite dans la même transaction quand tous les
   modules déclarés l'ont libérée. Deux libérations simultanées écrivent la même ligne : une seule
   passe, l'autre est reprise au passage suivant.
4. `fn::secrets_tenant_key_destroy` ne concerne plus que l'usage `secrets` (`in_use` retiré) ;
   `fn::secrets_tenant_key_retired` accepte `module` : clés que ce module n'a pas encore libérées.
5. **`lyxal_mail`** : `fn::mail_key_reseal_list` et `fn::mail_key_reseal` ; la tâche
   `mail.maintenance` rescelle clés de recherche et clé anti-spam puis libère l'ancienne clé, une
   heure au moins après son retrait (enveloppe scellée juste avant la rotation et pas encore posée).

Fonctions Core réutilisées : `fn::validation_fields_execute`, `_record`, `_required_string`,
`_regex`, `_starts_with`, `_integer`, `_datetime`, `_enum`, `_language_code`. Core et
cryptographie : aucun besoin nouveau (`FileKeys::reseal` existe). Ruptures : signature de
`FileKeys::new`, `FileKeys::destroy` remplacée par `release`, `in_use` retiré ; tous les appelants
mis à jour dans le même changement. Code d'erreur nouveau : `SECRETS_KEY_USER_UNKNOWN`.

## Possibilités SurrealDB évaluées

* Champ tableau `released_by` sur la clé : **retenu** (la transaction arbitre deux libérations) ;
  table de relation module → clé : non retenue (deux lignes distinctes, chacun pourrait ne pas voir
  l'autre et la clé ne serait jamais détruite).
* Identifiant de ligne = nom du module : **retenu** (lecture directe à chaque ouverture de trousseau).
* Permissions par table, transactions : **utilisées**. Seeds rejouables : **utilisés**.
* Plein texte, vecteurs, `LIVE`, `CHANGEFEED`, séquences, vues : sans objet.
* Index sur `mail_account.search_key.key_id` : non retenu, la liste est bornée à une organisation
  par l'index `mail_account_identity (tenant, identity)`.
