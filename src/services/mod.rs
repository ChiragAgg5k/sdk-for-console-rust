//! Service modules for Appwrite SDK

pub mod account;
pub use account::Account;
pub mod activities;
pub use activities::Activities;
pub mod affiliates;
pub use affiliates::Affiliates;
pub mod alerts;
pub use alerts::Alerts;
pub mod analytics;
pub use analytics::Analytics;
pub mod apps;
pub use apps::Apps;
pub mod avatars;
pub use avatars::Avatars;
pub mod backups;
pub use backups::Backups;
pub mod console;
pub use console::Console;
pub mod databases;
pub use databases::Databases;
pub mod documents_db;
pub use documents_db::DocumentsDB;
pub mod domains;
pub use domains::Domains;
pub mod embeddings;
pub use embeddings::Embeddings;
pub mod functions;
pub use functions::Functions;
pub mod graphql;
pub use graphql::Graphql;
pub mod growth;
pub use growth::Growth;
pub mod locale;
pub use locale::Locale;
pub mod logs;
pub use logs::Logs;
pub mod messaging;
pub use messaging::Messaging;
pub mod migrations;
pub use migrations::Migrations;
pub mod mongo;
pub use mongo::Mongo;
pub mod monitors;
pub use monitors::Monitors;
pub mod mysql;
pub use mysql::Mysql;
pub mod notifications;
pub use notifications::Notifications;
pub mod oauth2;
pub use oauth2::Oauth2;
pub mod organization;
pub use organization::Organization;
pub mod organizations;
pub use organizations::Organizations;
pub mod postgresql;
pub use postgresql::Postgresql;
pub mod presences;
pub use presences::Presences;
pub mod project;
pub use project::Project;
pub mod projects;
pub use projects::Projects;
pub mod proxy;
pub use proxy::Proxy;
pub mod advisor;
pub use advisor::Advisor;
pub mod sandboxes;
pub use sandboxes::Sandboxes;
pub mod sites;
pub use sites::Sites;
pub mod storage;
pub use storage::Storage;
pub mod tables_db;
pub use tables_db::TablesDB;
pub mod teams;
pub use teams::Teams;
pub mod tokens;
pub use tokens::Tokens;
pub mod usage;
pub use usage::Usage;
pub mod users;
pub use users::Users;
pub mod vcs;
pub use vcs::Vcs;
pub mod vectors_db;
pub use vectors_db::VectorsDB;
pub mod videos;
pub use videos::Videos;
pub mod waf;
pub use waf::Waf;
pub mod webhooks;
pub use webhooks::Webhooks;

use crate::client::Client;

/// Base trait for all Appwrite services
pub trait Service {
    /// Get a reference to the client
    fn client(&self) -> &Client;
}

// Re-export all services for convenience
pub struct Services {
    client: Client,
    account: Account,
    activities: Activities,
    affiliates: Affiliates,
    alerts: Alerts,
    analytics: Analytics,
    apps: Apps,
    avatars: Avatars,
    backups: Backups,
    console: Console,
    databases: Databases,
    documents_db: DocumentsDB,
    domains: Domains,
    embeddings: Embeddings,
    functions: Functions,
    graphql: Graphql,
    growth: Growth,
    locale: Locale,
    logs: Logs,
    messaging: Messaging,
    migrations: Migrations,
    mongo: Mongo,
    monitors: Monitors,
    mysql: Mysql,
    notifications: Notifications,
    oauth2: Oauth2,
    organization: Organization,
    organizations: Organizations,
    postgresql: Postgresql,
    presences: Presences,
    project: Project,
    projects: Projects,
    proxy: Proxy,
    advisor: Advisor,
    sandboxes: Sandboxes,
    sites: Sites,
    storage: Storage,
    tables_db: TablesDB,
    teams: Teams,
    tokens: Tokens,
    usage: Usage,
    users: Users,
    vcs: Vcs,
    vectors_db: VectorsDB,
    videos: Videos,
    waf: Waf,
    webhooks: Webhooks,
}

impl Services {
    /// Create new services instance
    pub fn new(client: Client) -> Self {
        Self {
            account: Account::new(&client),
            activities: Activities::new(&client),
            affiliates: Affiliates::new(&client),
            alerts: Alerts::new(&client),
            analytics: Analytics::new(&client),
            apps: Apps::new(&client),
            avatars: Avatars::new(&client),
            backups: Backups::new(&client),
            console: Console::new(&client),
            databases: Databases::new(&client),
            documents_db: DocumentsDB::new(&client),
            domains: Domains::new(&client),
            embeddings: Embeddings::new(&client),
            functions: Functions::new(&client),
            graphql: Graphql::new(&client),
            growth: Growth::new(&client),
            locale: Locale::new(&client),
            logs: Logs::new(&client),
            messaging: Messaging::new(&client),
            migrations: Migrations::new(&client),
            mongo: Mongo::new(&client),
            monitors: Monitors::new(&client),
            mysql: Mysql::new(&client),
            notifications: Notifications::new(&client),
            oauth2: Oauth2::new(&client),
            organization: Organization::new(&client),
            organizations: Organizations::new(&client),
            postgresql: Postgresql::new(&client),
            presences: Presences::new(&client),
            project: Project::new(&client),
            projects: Projects::new(&client),
            proxy: Proxy::new(&client),
            advisor: Advisor::new(&client),
            sandboxes: Sandboxes::new(&client),
            sites: Sites::new(&client),
            storage: Storage::new(&client),
            tables_db: TablesDB::new(&client),
            teams: Teams::new(&client),
            tokens: Tokens::new(&client),
            usage: Usage::new(&client),
            users: Users::new(&client),
            vcs: Vcs::new(&client),
            vectors_db: VectorsDB::new(&client),
            videos: Videos::new(&client),
            waf: Waf::new(&client),
            webhooks: Webhooks::new(&client),
            client,
        }
    }

    /// Get client reference
    pub fn client(&self) -> &Client {
        &self.client
    }

    /// Get Account service
    pub fn account(&self) -> &Account {
        &self.account
    }
    /// Get Activities service
    pub fn activities(&self) -> &Activities {
        &self.activities
    }
    /// Get Affiliates service
    pub fn affiliates(&self) -> &Affiliates {
        &self.affiliates
    }
    /// Get Alerts service
    pub fn alerts(&self) -> &Alerts {
        &self.alerts
    }
    /// Get Analytics service
    pub fn analytics(&self) -> &Analytics {
        &self.analytics
    }
    /// Get Apps service
    pub fn apps(&self) -> &Apps {
        &self.apps
    }
    /// Get Avatars service
    pub fn avatars(&self) -> &Avatars {
        &self.avatars
    }
    /// Get Backups service
    pub fn backups(&self) -> &Backups {
        &self.backups
    }
    /// Get Console service
    pub fn console(&self) -> &Console {
        &self.console
    }
    /// Get Databases service
    pub fn databases(&self) -> &Databases {
        &self.databases
    }
    /// Get DocumentsDB service
    pub fn documents_db(&self) -> &DocumentsDB {
        &self.documents_db
    }
    /// Get Domains service
    pub fn domains(&self) -> &Domains {
        &self.domains
    }
    /// Get Embeddings service
    pub fn embeddings(&self) -> &Embeddings {
        &self.embeddings
    }
    /// Get Functions service
    pub fn functions(&self) -> &Functions {
        &self.functions
    }
    /// Get Graphql service
    pub fn graphql(&self) -> &Graphql {
        &self.graphql
    }
    /// Get Growth service
    pub fn growth(&self) -> &Growth {
        &self.growth
    }
    /// Get Locale service
    pub fn locale(&self) -> &Locale {
        &self.locale
    }
    /// Get Logs service
    pub fn logs(&self) -> &Logs {
        &self.logs
    }
    /// Get Messaging service
    pub fn messaging(&self) -> &Messaging {
        &self.messaging
    }
    /// Get Migrations service
    pub fn migrations(&self) -> &Migrations {
        &self.migrations
    }
    /// Get Mongo service
    pub fn mongo(&self) -> &Mongo {
        &self.mongo
    }
    /// Get Monitors service
    pub fn monitors(&self) -> &Monitors {
        &self.monitors
    }
    /// Get Mysql service
    pub fn mysql(&self) -> &Mysql {
        &self.mysql
    }
    /// Get Notifications service
    pub fn notifications(&self) -> &Notifications {
        &self.notifications
    }
    /// Get Oauth2 service
    pub fn oauth2(&self) -> &Oauth2 {
        &self.oauth2
    }
    /// Get Organization service
    pub fn organization(&self) -> &Organization {
        &self.organization
    }
    /// Get Organizations service
    pub fn organizations(&self) -> &Organizations {
        &self.organizations
    }
    /// Get Postgresql service
    pub fn postgresql(&self) -> &Postgresql {
        &self.postgresql
    }
    /// Get Presences service
    pub fn presences(&self) -> &Presences {
        &self.presences
    }
    /// Get Project service
    pub fn project(&self) -> &Project {
        &self.project
    }
    /// Get Projects service
    pub fn projects(&self) -> &Projects {
        &self.projects
    }
    /// Get Proxy service
    pub fn proxy(&self) -> &Proxy {
        &self.proxy
    }
    /// Get Advisor service
    pub fn advisor(&self) -> &Advisor {
        &self.advisor
    }
    /// Get Sandboxes service
    pub fn sandboxes(&self) -> &Sandboxes {
        &self.sandboxes
    }
    /// Get Sites service
    pub fn sites(&self) -> &Sites {
        &self.sites
    }
    /// Get Storage service
    pub fn storage(&self) -> &Storage {
        &self.storage
    }
    /// Get TablesDB service
    pub fn tables_db(&self) -> &TablesDB {
        &self.tables_db
    }
    /// Get Teams service
    pub fn teams(&self) -> &Teams {
        &self.teams
    }
    /// Get Tokens service
    pub fn tokens(&self) -> &Tokens {
        &self.tokens
    }
    /// Get Usage service
    pub fn usage(&self) -> &Usage {
        &self.usage
    }
    /// Get Users service
    pub fn users(&self) -> &Users {
        &self.users
    }
    /// Get Vcs service
    pub fn vcs(&self) -> &Vcs {
        &self.vcs
    }
    /// Get VectorsDB service
    pub fn vectors_db(&self) -> &VectorsDB {
        &self.vectors_db
    }
    /// Get Videos service
    pub fn videos(&self) -> &Videos {
        &self.videos
    }
    /// Get Waf service
    pub fn waf(&self) -> &Waf {
        &self.waf
    }
    /// Get Webhooks service
    pub fn webhooks(&self) -> &Webhooks {
        &self.webhooks
    }
}
