//! Accès aux fonctions SurrealQL de `lyxal_connect` : un appel typé d'une ligne par fonction
//! publique (`LyxalSurrealCall::call_fn`). Les règles (droits, visibilité, états, réservations,
//! journal) restent dans SurrealQL ; la session SurrealDB du client détermine l'appelant (session
//! système de l'hôte, personne, compte de service). Les fonctions des connecteurs
//! (`fn::connect_op_*`) ne passent jamais par ce store : seul [`crate::ConnectorRunner`] les
//! appelle, sous l'accès sans droits.

use async_trait::async_trait;
use lyxal_surreal::{
    ConflictReplay, LyxalSurrealCall, LyxalSurrealError, SurrealPool, SurrealValue,
};
use surrealdb::engine::any::Any;
use surrealdb::Surreal;

use crate::models::{
    AppCreateParams, AppDeleted, AppDiscarded, AppListParams, AppListResult, AppRefParams,
    AppResolveParams, AppResolved, AppSecretDestroyed, AppUpdateParams, AppView, AuditListParams,
    AuditListResult, AuditVerifyParams, AuditVerifyResult, CatalogAnnounceParams, CatalogProgress,
    CatalogRefuseParams, CatalogRefused, CatalogStatus, CatalogStatusParams,
    ConnectionActivateParams, ConnectionCreateParams, ConnectionListParams, ConnectionListResult,
    ConnectionRefParams, ConnectionTestParams, ConnectionUpdateParams, ConnectionView,
    DefinitionGetParams, DefinitionListParams, DefinitionListResult, DefinitionResult,
    DefinitionToggleParams, DefinitionToggleResult, DefinitionVersionsParams,
    DefinitionVersionsResult, InboxAckParams, InboxGetParams, InboxListParams, InboxListResult,
    InboxRecordParams, InboxRecorded, InboxView, OauthAddressCheckParams, OauthAddressChecked,
    OauthBeginParams, OauthBegun, OauthCompleteParams, OauthCompleted, OauthConsumeParams,
    OauthConsumed, OauthFailParams, OauthFailed, OperationGetParams, OperationPrepareParams,
    OperationPrepared, OperationResult, OperationSearchParams, OperationSearchResult,
    PackageGetParams, PackageListParams, PackageListResult, PackageRegisterParams,
    PackageRegistered, PackageView, PublishBeginParams, PublishBegun, PublishFailParams,
    PublishFailed, PurgeParams, PurgeResult, RefreshClaim, RefreshClaimParams,
    RefreshCompleteParams, RefreshCompleted, RefreshDueList, RefreshDueParams, RefreshExtendParams,
    RefreshExtended, RefreshFailParams, RefreshFailed, RefreshReleaseParams, RefreshReleased,
    RemoteCleanupClaimParams, RemoteCleanupClaimed, RemoteCleanupDue, RemoteCleanupDueParams,
    RemoteCleanupRecordParams, RemoteCleanupRecorded, RenewDueList, RenewDueParams, RenewedParams,
    SettingsGetParams, SettingsResult, SettingsSetParams, SourceGetParams, SourceResult,
    TriggerUpdateParams, UsableListParams, UsableListResult, UsageFlushParams, UsageFlushed,
    UsageListParams, UsageListResult, UsageTouchParams, UsageTouched, WebhookCallPrepared,
    WebhookCreateParams, WebhookCreated, WebhookLifecycleParams, WebhookListParams,
    WebhookListResult, WebhookRefParams, WebhookResolveParams, WebhookResolved,
    WebhookSystemParams, WebhookView,
};
use crate::models::{
    DefinitionAuth, DefinitionAuthParams, HealthParams, HealthSummary, PollClaim, PollClaimParams,
    PollCommitParams, PollCommitted, PollRefParams, PollView, PreviousDueList, PreviousDueParams,
    PreviousRemoved, PreviousRemovedParams, RemoteDeleteParams, RemoteDeleteRecorded,
    RemoteRevokeParams, RemoteRevokeRecorded, TeardownList, TeardownListParams, TriggerListParams,
    TriggerListResult, TriggerSubscribeParams, WebhookLearnParams, WebhookLearned, WebhookRevealed,
    WebhookRotateAbortParams, WebhookRotateBeginParams, WebhookRotateBegun,
    WebhookRotateCommitParams, WebhookRotateFinished, WebhookTeardownParams,
};

/// Store de `lyxal_connect` sur un client SurrealDB (`Surreal<Any>`), ou sur le pool de
/// connexions de la session système de l'hôte (`SurrealPool`) : chaque appel prend alors le
/// client du tour suivant. Une copie du store partage la session de l'original.
#[derive(Clone)]
pub struct ConnectStore {
    db: SurrealPool,
}

#[async_trait]
impl LyxalSurrealCall for ConnectStore {
    fn surreal_client(&self) -> &Surreal<Any> {
        self.db.client()
    }
}

type Call<T> = Result<T, LyxalSurrealError>;

/// Rejeu d'un appel après un conflit d'écriture transitoire de SurrealDB : 8 rejeux au plus.
const CONFLICT_REPLAY: ConflictReplay = ConflictReplay::new(8);

impl ConnectStore {
    /// Store sur un client déjà connecté (espace de noms et base choisis), ou sur un pool de
    /// clients de la même session.
    pub fn new(db: impl Into<SurrealPool>) -> Self {
        Self { db: db.into() }
    }

    /// Appel d'une fonction publique, rejoué après un conflit d'écriture transitoire de SurrealDB
    /// (contrôle de concurrence optimiste) : la transaction en conflit n'a rien validé (ni ligne,
    /// ni journal, ni événement), le rejeu est donc sûr et relit l'état écrit par l'autre
    /// transaction (désabonnement pendant la réservation d'une passe, renouvellement pendant un
    /// usage…). Après les rejeux, ou pour toute autre erreur, l'erreur est rendue telle quelle
    /// (`lyxal_surreal::ConflictReplay`).
    async fn call<T, P>(&self, function: &str, params: P) -> Call<T>
    where
        T: SurrealValue + Send,
        P: SurrealValue + Clone + Send + Sync + 'static,
    {
        self.call_fn_replayed(CONFLICT_REPLAY, function, params)
            .await
    }

    // ------------------------------------------------------------------ réglages

    /// `fn::connect_settings_get` : réglages effectifs et propres d'une portée.
    pub async fn settings_get(&self, params: SettingsGetParams) -> Call<SettingsResult> {
        self.call("connect_settings_get", params).await
    }

    /// `fn::connect_settings_set` : réglages modifiés.
    pub async fn settings_set(&self, params: SettingsSetParams) -> Call<SettingsResult> {
        self.call("connect_settings_set", params).await
    }

    // ------------------------------------------------------------------ catalogue

    /// `fn::connect_definition_list` : connecteurs en service permis pour la portée.
    pub async fn definition_list(
        &self,
        params: DefinitionListParams,
    ) -> Call<DefinitionListResult> {
        self.call("connect_definition_list", params).await
    }

    /// `fn::connect_definition_get` : version en service et données complètes.
    pub async fn definition_get(&self, params: DefinitionGetParams) -> Call<DefinitionResult> {
        self.call("connect_definition_get", params).await
    }

    /// `fn::connect_definition_operation_get` : opération d'une version en service.
    pub async fn definition_operation_get(
        &self,
        params: OperationGetParams,
    ) -> Call<OperationResult> {
        self.call("connect_definition_operation_get", params).await
    }

    /// `fn::connect_catalog_announce` (session système) : paquets de la release annoncés, tâche
    /// d'enregistrement lancée.
    pub async fn catalog_announce(&self, params: CatalogAnnounceParams) -> Call<CatalogProgress> {
        self.call("connect_catalog_announce", params).await
    }

    /// `fn::connect_catalog_status` : avancement, paquets en attente et refusés.
    pub async fn catalog_status(&self, params: CatalogStatusParams) -> Call<CatalogStatus> {
        self.call("connect_catalog_status", params).await
    }

    /// `fn::connect_catalog_refuse` (session système) : paquet annoncé refusé.
    pub async fn catalog_refuse(&self, params: CatalogRefuseParams) -> Call<CatalogRefused> {
        self.call("connect_catalog_refuse", params).await
    }

    /// `fn::connect_package_register` (session système) : paquet enregistré au catalogue.
    pub async fn package_register(&self, params: PackageRegisterParams) -> Call<PackageRegistered> {
        self.call("connect_package_register", params).await
    }

    /// `fn::connect_package_get` (session système, `connect.worker` ou
    /// `connect.installation.manage`) : paquet enregistré et sa liasse.
    pub async fn package_get(&self, params: PackageGetParams) -> Call<PackageView> {
        self.call("connect_package_get", params).await
    }

    /// `fn::connect_package_list` : catalogue publié (paquets enregistrés).
    pub async fn package_list(&self, params: PackageListParams) -> Call<PackageListResult> {
        self.call("connect_package_list", params).await
    }

    /// `fn::connect_operation_search` : recherche par opération.
    pub async fn operation_search(
        &self,
        params: OperationSearchParams,
    ) -> Call<OperationSearchResult> {
        self.call("connect_operation_search", params).await
    }

    /// `fn::connect_definition_enable` : connecteur réactivé pour la portée.
    pub async fn definition_enable(
        &self,
        params: DefinitionToggleParams,
    ) -> Call<DefinitionToggleResult> {
        self.call("connect_definition_enable", params).await
    }

    /// `fn::connect_definition_disable` : connecteur désactivé pour la portée.
    pub async fn definition_disable(
        &self,
        params: DefinitionToggleParams,
    ) -> Call<DefinitionToggleResult> {
        self.call("connect_definition_disable", params).await
    }

    /// `fn::connect_definition_versions` : versions publiées d'un connecteur.
    pub async fn definition_versions(
        &self,
        params: DefinitionVersionsParams,
    ) -> Call<DefinitionVersionsResult> {
        self.call("connect_definition_versions", params).await
    }

    /// `fn::connect_definition_source_get` : texte d'une version publiée.
    pub async fn definition_source_get(&self, params: SourceGetParams) -> Call<SourceResult> {
        self.call("connect_definition_source_get", params).await
    }

    // ------------------------------------------------------------------ publication

    /// `fn::connect_definition_publish_begin` : jeton de publication et action à mener.
    pub async fn definition_publish_begin(&self, params: PublishBeginParams) -> Call<PublishBegun> {
        self.call("connect_definition_publish_begin", params).await
    }

    /// `fn::connect_definition_publish_fail` : installation ou publication refusée journalisée.
    pub async fn definition_publish_fail(&self, params: PublishFailParams) -> Call<PublishFailed> {
        self.call("connect_definition_publish_fail", params).await
    }

    // ------------------------------------------------------------------ applications

    /// `fn::connect_app_create` : application OAuth créée.
    pub async fn app_create(&self, params: AppCreateParams) -> Call<AppView> {
        self.call("connect_app_create", params).await
    }

    /// `fn::connect_app_update` : application modifiée.
    pub async fn app_update(&self, params: AppUpdateParams) -> Call<AppView> {
        self.call("connect_app_update", params).await
    }

    /// `fn::connect_app_get` : application, sans secret.
    pub async fn app_get(&self, params: AppRefParams) -> Call<AppView> {
        self.call("connect_app_get", params).await
    }

    /// `fn::connect_app_list` : applications d'une portée.
    pub async fn app_list(&self, params: AppListParams) -> Call<AppListResult> {
        self.call("connect_app_list", params).await
    }

    /// `fn::connect_app_disable` : application désactivée.
    pub async fn app_disable(&self, params: AppRefParams) -> Call<AppView> {
        self.call("connect_app_disable", params).await
    }

    /// `fn::connect_app_delete` : application supprimée (son secret client est détruit avant,
    /// par [`Self::app_secret_destroy`]).
    pub async fn app_delete(&self, params: AppRefParams) -> Call<AppDeleted> {
        self.call("connect_app_delete", params).await
    }

    /// `fn::connect_app_discard` (session système) : application propre à une connexion, jamais
    /// servie, retirée avec son secret client.
    pub async fn app_discard(&self, params: AppRefParams) -> Call<AppDiscarded> {
        self.call("connect_app_discard", params).await
    }

    /// `fn::connect_app_signing_key_stored` (session système) : la clé de signature des
    /// requêtes de l'application vient d'être rangée dans `lyxal_secrets`.
    pub async fn app_signing_key_stored(&self, params: AppRefParams) -> Call<AppView> {
        self.call("connect_app_signing_key_stored", params).await
    }

    /// `fn::connect_app_signing_key_destroy` (session système) : clé de signature des requêtes
    /// d'une application sans connexion détruite, avant la suppression de l'application.
    pub async fn app_signing_key_destroy(&self, params: AppRefParams) -> Call<AppView> {
        self.call("connect_app_signing_key_destroy", params).await
    }

    /// `fn::connect_app_secret_destroy` (session système) : secret client d'une application
    /// partagée sans connexion détruit, avant la suppression de l'application.
    pub async fn app_secret_destroy(&self, params: AppRefParams) -> Call<AppSecretDestroyed> {
        self.call("connect_app_secret_destroy", params).await
    }

    /// `fn::connect_app_resolve` : application d'une organisation et d'un connecteur.
    pub async fn app_resolve(&self, params: AppResolveParams) -> Call<AppResolved> {
        self.call("connect_app_resolve", params).await
    }

    // ------------------------------------------------------------------ connexions

    /// `fn::connect_connection_create` : connexion créée (pending).
    pub async fn connection_create(&self, params: ConnectionCreateParams) -> Call<ConnectionView> {
        self.call("connect_connection_create", params).await
    }

    /// `fn::connect_connection_activate` : connexion activée après un essai réussi.
    pub async fn connection_activate(
        &self,
        params: ConnectionActivateParams,
    ) -> Call<ConnectionView> {
        self.call("connect_connection_activate", params).await
    }

    /// `fn::connect_connection_get` : connexion visible.
    pub async fn connection_get(&self, params: ConnectionRefParams) -> Call<ConnectionView> {
        self.call("connect_connection_get", params).await
    }

    /// `fn::connect_connection_list` : connexions visibles d'une organisation.
    pub async fn connection_list(
        &self,
        params: ConnectionListParams,
    ) -> Call<ConnectionListResult> {
        self.call("connect_connection_list", params).await
    }

    /// `fn::connect_connection_update` : libellé, partage ou configuration modifiés.
    pub async fn connection_update(&self, params: ConnectionUpdateParams) -> Call<ConnectionView> {
        self.call("connect_connection_update", params).await
    }

    /// `fn::connect_connection_revoke` : connexion révoquée.
    pub async fn connection_revoke(&self, params: ConnectionRefParams) -> Call<ConnectionView> {
        self.call("connect_connection_revoke", params).await
    }

    /// `fn::connect_connection_delete` : connexion supprimée.
    pub async fn connection_delete(&self, params: ConnectionRefParams) -> Call<ConnectionView> {
        self.call("connect_connection_delete", params).await
    }

    /// `fn::connect_connection_secret_destroy` : secret d'une connexion supprimée détruit
    /// (session système ; rejouable).
    pub async fn connection_secret_destroy(
        &self,
        params: ConnectionRefParams,
    ) -> Call<ConnectionView> {
        self.call("connect_connection_secret_destroy", params).await
    }

    /// `fn::connect_connection_cleanup_hold` : jeton d'une connexion supprimée gardé tant que des
    /// suppressions chez le fournisseur restent à reprendre (session système).
    pub async fn connection_cleanup_hold(
        &self,
        params: ConnectionRefParams,
    ) -> Call<ConnectionView> {
        self.call("connect_connection_cleanup_hold", params).await
    }

    /// `fn::connect_connection_test_record` : résultat d'une opération d'essai.
    pub async fn connection_test_record(
        &self,
        params: ConnectionTestParams,
    ) -> Call<ConnectionView> {
        self.call("connect_connection_test_record", params).await
    }

    /// `fn::connect_connection_usable_list` : connexions qu'un acteur peut utiliser.
    pub async fn connection_usable_list(&self, params: UsableListParams) -> Call<UsableListResult> {
        self.call("connect_connection_usable_list", params).await
    }

    // ------------------------------------------------------------------ autorisation

    /// `fn::connect_oauth_begin` : parcours d'autorisation ouvert.
    pub async fn oauth_begin(&self, params: OauthBeginParams) -> Call<OauthBegun> {
        self.call("connect_oauth_begin", params).await
    }

    /// `fn::connect_oauth_consume` : retour du fournisseur consommé.
    pub async fn oauth_consume(&self, params: OauthConsumeParams) -> Call<OauthConsumed> {
        self.call("connect_oauth_consume", params).await
    }

    /// `fn::connect_oauth_address_check` : étiquettes `token` contrôlées, rien n'est écrit.
    pub async fn oauth_address_check(
        &self,
        params: OauthAddressCheckParams,
    ) -> Call<OauthAddressChecked> {
        self.call("connect_oauth_address_check", params).await
    }

    /// `fn::connect_oauth_complete` : connexion créée ou réautorisée.
    pub async fn oauth_complete(&self, params: OauthCompleteParams) -> Call<OauthCompleted> {
        self.call("connect_oauth_complete", params).await
    }

    /// `fn::connect_oauth_fail` : parcours conclu en échec.
    pub async fn oauth_fail(&self, params: OauthFailParams) -> Call<OauthFailed> {
        self.call("connect_oauth_fail", params).await
    }

    // ------------------------------------------------------------------ exécution

    /// `fn::connect_operation_prepare` : appel d'une opération préparé.
    pub async fn operation_prepare(
        &self,
        params: OperationPrepareParams,
    ) -> Call<OperationPrepared> {
        self.call("connect_operation_prepare", params).await
    }

    /// `fn::connect_usage_touch` : dernier usage noté.
    pub async fn usage_touch(&self, params: UsageTouchParams) -> Call<UsageTouched> {
        self.call("connect_usage_touch", params).await
    }

    /// `fn::connect_usage_flush` : cumuls d'un nœud ajoutés aux compteurs (session système).
    pub async fn usage_flush(&self, params: UsageFlushParams) -> Call<UsageFlushed> {
        self.call("connect_usage_flush", params).await
    }

    /// `fn::connect_usage_list` : compteurs d'utilisation d'une organisation sur une période.
    pub async fn usage_list(&self, params: UsageListParams) -> Call<UsageListResult> {
        self.call("connect_usage_list", params).await
    }

    // ------------------------------------------------------------------ renouvellement

    /// `fn::connect_refresh_claim` : renouvellement réservé.
    pub async fn refresh_claim(&self, params: RefreshClaimParams) -> Call<RefreshClaim> {
        self.call("connect_refresh_claim", params).await
    }

    /// `fn::connect_refresh_extend` : réservation prolongée pendant l'échange.
    pub async fn refresh_extend(&self, params: RefreshExtendParams) -> Call<RefreshExtended> {
        self.call("connect_refresh_extend", params).await
    }

    /// `fn::connect_refresh_complete` : nouveau secret écrit et renouvellement enregistré, dans
    /// la transaction qui vérifie la réservation.
    pub async fn refresh_complete(&self, params: RefreshCompleteParams) -> Call<RefreshCompleted> {
        self.call("connect_refresh_complete", params).await
    }

    /// `fn::connect_refresh_fail` : renouvellement en échec enregistré.
    pub async fn refresh_fail(&self, params: RefreshFailParams) -> Call<RefreshFailed> {
        self.call("connect_refresh_fail", params).await
    }

    /// `fn::connect_refresh_release` : réservation libérée sans issue (jeton remplacé
    /// entre-temps par une valeur plus récente).
    pub async fn refresh_release(&self, params: RefreshReleaseParams) -> Call<RefreshReleased> {
        self.call("connect_refresh_release", params).await
    }

    /// `fn::connect_refresh_due` : connexions à renouveler par la tâche de fond.
    pub async fn refresh_due(&self, params: RefreshDueParams) -> Call<RefreshDueList> {
        self.call("connect_refresh_due", params).await
    }

    // ------------------------------------------------------------------ webhooks

    /// `fn::connect_webhook_create` : point d'arrivée créé, origine de son secret et cycle de
    /// vie de son abonnement.
    pub async fn webhook_create(&self, params: WebhookCreateParams) -> Call<WebhookCreated> {
        self.call("connect_webhook_create", params).await
    }

    /// `fn::connect_webhook_call_prepare` : contexte d'un appel du cycle de vie de
    /// l'abonnement d'un point d'arrivée (session système).
    pub async fn webhook_call_prepare(
        &self,
        params: WebhookSystemParams,
    ) -> Call<WebhookCallPrepared> {
        self.call("connect_webhook_call_prepare", params).await
    }

    /// `fn::connect_webhook_lifecycle` : renouvellement demandé par le fournisseur (session
    /// système).
    pub async fn webhook_lifecycle(&self, params: WebhookLifecycleParams) -> Call<WebhookView> {
        self.call("connect_webhook_lifecycle", params).await
    }

    /// `fn::connect_webhook_secret_destroy` : secret de signature d'un point retiré ou expiré
    /// détruit aussitôt (session système).
    pub async fn webhook_secret_destroy(&self, params: WebhookSystemParams) -> Call<WebhookView> {
        self.call("connect_webhook_secret_destroy", params).await
    }

    /// `fn::connect_webhook_get` : point d'arrivée.
    pub async fn webhook_get(&self, params: WebhookRefParams) -> Call<WebhookView> {
        self.call("connect_webhook_get", params).await
    }

    /// `fn::connect_webhook_list` : points d'arrivée d'une portée.
    pub async fn webhook_list(&self, params: WebhookListParams) -> Call<WebhookListResult> {
        self.call("connect_webhook_list", params).await
    }

    /// `fn::connect_webhook_delete` : point d'arrivée retiré.
    pub async fn webhook_delete(&self, params: WebhookRefParams) -> Call<WebhookView> {
        self.call("connect_webhook_delete", params).await
    }

    /// `fn::connect_webhook_resolve` : point d'arrivée d'une adresse reçue.
    pub async fn webhook_resolve(&self, params: WebhookResolveParams) -> Call<WebhookResolved> {
        self.call("connect_webhook_resolve", params).await
    }

    /// `fn::connect_inbox_record` : message reçu rangé une fois.
    pub async fn inbox_record(&self, params: InboxRecordParams) -> Call<InboxRecorded> {
        self.call("connect_inbox_record", params).await
    }

    /// `fn::connect_inbox_list` : messages reçus, sans corps.
    pub async fn inbox_list(&self, params: InboxListParams) -> Call<InboxListResult> {
        self.call("connect_inbox_list", params).await
    }

    /// `fn::connect_inbox_get` : message reçu avec son corps.
    pub async fn inbox_get(&self, params: InboxGetParams) -> Call<InboxView> {
        self.call("connect_inbox_get", params).await
    }

    /// `fn::connect_inbox_ack` : traitement du message noté.
    pub async fn inbox_ack(&self, params: InboxAckParams) -> Call<InboxView> {
        self.call("connect_inbox_ack", params).await
    }

    /// `fn::connect_webhook_renew_due` : abonnements à renouveler.
    pub async fn webhook_renew_due(&self, params: RenewDueParams) -> Call<RenewDueList> {
        self.call("connect_webhook_renew_due", params).await
    }

    /// `fn::connect_webhook_renewed` : renouvellement d'un abonnement enregistré.
    pub async fn webhook_renewed(&self, params: RenewedParams) -> Call<WebhookView> {
        self.call("connect_webhook_renewed", params).await
    }

    /// `fn::connect_webhook_call_prepare` en mode suppression d'une connexion (session système) :
    /// contexte de la suppression d'un abonnement chez le fournisseur.
    pub async fn webhook_teardown_prepare(
        &self,
        params: WebhookTeardownParams,
    ) -> Call<WebhookCallPrepared> {
        self.call("connect_webhook_call_prepare", params).await
    }

    /// `fn::connect_webhook_teardown_list` : points d'arrivée à abonnement d'une connexion
    /// supprimée (session système).
    pub async fn webhook_teardown_list(&self, params: TeardownListParams) -> Call<TeardownList> {
        self.call("connect_webhook_teardown_list", params).await
    }

    /// `fn::connect_webhook_previous_due` : anciens abonnements recréés par une rotation à
    /// supprimer chez le fournisseur (session système).
    pub async fn webhook_previous_due(&self, params: PreviousDueParams) -> Call<PreviousDueList> {
        self.call("connect_webhook_previous_due", params).await
    }

    /// `fn::connect_webhook_previous_removed` : issue de la suppression d'un ancien abonnement
    /// notée (oublié, essai compté, ou abandon) et journalisée (session système).
    pub async fn webhook_previous_removed(
        &self,
        params: PreviousRemovedParams,
    ) -> Call<PreviousRemoved> {
        self.call("connect_webhook_previous_removed", params).await
    }

    /// `fn::connect_webhook_remote_delete_record` : issue de la suppression d'un abonnement
    /// chez le fournisseur notée au journal (session système).
    pub async fn webhook_remote_delete_record(
        &self,
        params: RemoteDeleteParams,
    ) -> Call<RemoteDeleteRecorded> {
        self.call("connect_webhook_remote_delete_record", params)
            .await
    }

    /// `fn::connect_webhook_url_reveal` : réaffichage de l'adresse compté et journalisé (au nom
    /// de l'appelant) ; l'hôte lit la clé dans `lyxal_secrets`.
    pub async fn webhook_url_reveal(&self, params: WebhookRefParams) -> Call<WebhookRevealed> {
        self.call("connect_webhook_url_reveal", params).await
    }

    /// `fn::connect_webhook_rotate_begin` : rotation du secret de signature commencée (au nom de
    /// l'appelant).
    pub async fn webhook_rotate_begin(
        &self,
        params: WebhookRotateBeginParams,
    ) -> Call<WebhookRotateBegun> {
        self.call("connect_webhook_rotate_begin", params).await
    }

    /// `fn::connect_webhook_rotate_commit` : bascule d'une rotation (session système).
    pub async fn webhook_rotate_commit(
        &self,
        params: WebhookRotateCommitParams,
    ) -> Call<WebhookView> {
        self.call("connect_webhook_rotate_commit", params).await
    }

    /// `fn::connect_webhook_rotate_remote_mark` : envoi du nouveau secret à un abonnement
    /// modifié en place marqué, juste avant l'écriture chez le fournisseur (session système).
    pub async fn webhook_rotate_remote_mark(
        &self,
        params: WebhookSystemParams,
    ) -> Call<WebhookView> {
        self.call("connect_webhook_rotate_remote_mark", params)
            .await
    }

    /// `fn::connect_webhook_rotate_abort` : rotation en attente abandonnée, nouveau secret
    /// détruit (session système ; nouveau secret déjà envoyé : seulement si le fournisseur garde
    /// à coup sûr l'ancien).
    pub async fn webhook_rotate_abort(
        &self,
        params: WebhookRotateAbortParams,
    ) -> Call<WebhookView> {
        self.call("connect_webhook_rotate_abort", params).await
    }

    /// `fn::connect_webhook_rotate_settled` : bascule à issue inconnue confirmée après la
    /// réécriture du nouveau secret chez le fournisseur (session système ou `connect.worker`).
    pub async fn webhook_rotate_settled(&self, params: WebhookSystemParams) -> Call<WebhookView> {
        self.call("connect_webhook_rotate_settled", params).await
    }

    /// `fn::connect_webhook_rotate_finish` : ancien secret détruit à la fin du chevauchement
    /// (session système).
    pub async fn webhook_rotate_finish(
        &self,
        params: WebhookSystemParams,
    ) -> Call<WebhookRotateFinished> {
        self.call("connect_webhook_rotate_finish", params).await
    }

    /// `fn::connect_webhook_secret_learn` : rangement du secret reçu à la poignée de main
    /// réservé (avec échéance), confirmé après le rangement, ou levé (session système).
    pub async fn webhook_secret_learn(&self, params: WebhookLearnParams) -> Call<WebhookLearned> {
        self.call("connect_webhook_secret_learn", params).await
    }

    // ------------------------------------------------------------------ interrogation

    /// `fn::connect_trigger_subscribe` : abonnement d'une connexion à un déclencheur polling.
    pub async fn trigger_subscribe(&self, params: TriggerSubscribeParams) -> Call<PollView> {
        self.call("connect_trigger_subscribe", params).await
    }

    /// `fn::connect_trigger_unsubscribe` : désabonnement.
    pub async fn trigger_unsubscribe(&self, params: PollRefParams) -> Call<PollView> {
        self.call("connect_trigger_unsubscribe", params).await
    }

    /// `fn::connect_trigger_update` : intervalle d'un abonnement d'interrogation modifié.
    pub async fn trigger_update(&self, params: TriggerUpdateParams) -> Call<PollView> {
        self.call("connect_trigger_update", params).await
    }

    /// `fn::connect_trigger_list` : abonnements d'interrogation d'une organisation.
    pub async fn trigger_list(&self, params: TriggerListParams) -> Call<TriggerListResult> {
        self.call("connect_trigger_list", params).await
    }

    /// `fn::connect_poll_claim` : abonnements dus réservés sous bail à génération (session
    /// système).
    pub async fn poll_claim(&self, params: PollClaimParams) -> Call<PollClaim> {
        self.call("connect_poll_claim", params).await
    }

    /// `fn::connect_poll_commit` : page d'une passe enregistrée (session système).
    pub async fn poll_commit(&self, params: PollCommitParams) -> Call<PollCommitted> {
        self.call("connect_poll_commit", params).await
    }

    // ------------------------------------------------------------------ journal, maintenance

    /// `fn::connect_audit_list` : entrées du journal d'une portée.
    pub async fn audit_list(&self, params: AuditListParams) -> Call<AuditListResult> {
        self.call("connect_audit_list", params).await
    }

    /// `fn::connect_audit_verify` : chaîne du journal vérifiée.
    pub async fn audit_verify(&self, params: AuditVerifyParams) -> Call<AuditVerifyResult> {
        self.call("connect_audit_verify", params).await
    }

    /// `fn::connect_remote_cleanup_due` : reprises échues abandonnées et connexions au jeton
    /// gardé à finir (session système).
    pub async fn remote_cleanup_due(
        &self,
        params: RemoteCleanupDueParams,
    ) -> Call<RemoteCleanupDue> {
        self.call("connect_remote_cleanup_due", params).await
    }

    /// `fn::connect_remote_cleanup_claim` : une reprise due réservée sous bail à génération,
    /// juste avant son appel (session système).
    pub async fn remote_cleanup_claim(
        &self,
        params: RemoteCleanupClaimParams,
    ) -> Call<RemoteCleanupClaimed> {
        self.call("connect_remote_cleanup_claim", params).await
    }

    /// `fn::connect_remote_cleanup_record` : issue d'une reprise notée (session système).
    pub async fn remote_cleanup_record(
        &self,
        params: RemoteCleanupRecordParams,
    ) -> Call<RemoteCleanupRecorded> {
        self.call("connect_remote_cleanup_record", params).await
    }

    /// `fn::connect_purge_due` : sessions, jetons et messages échus purgés.
    pub async fn purge_due(&self, params: PurgeParams) -> Call<PurgeResult> {
        self.call("connect_purge_due", params).await
    }

    // ------------------------------------------------------------------ appui de l'hôte

    /// `fn::connect_definition_auth` : moyen d'authentification de la version en service
    /// (session système ou `connect.worker`).
    pub async fn definition_auth(&self, params: DefinitionAuthParams) -> Call<DefinitionAuth> {
        self.call("connect_definition_auth", params).await
    }

    /// `fn::connect_connection_remote_revoke_record` : issue d'une révocation chez le
    /// fournisseur notée au journal (session système).
    pub async fn connection_remote_revoke_record(
        &self,
        params: RemoteRevokeParams,
    ) -> Call<RemoteRevokeRecorded> {
        self.call("connect_connection_remote_revoke_record", params)
            .await
    }

    /// `fn::connect_health` : résumé de la sonde (session système ou `connect.worker`).
    pub async fn health(&self, params: HealthParams) -> Call<HealthSummary> {
        self.call("connect_health", params).await
    }
}
