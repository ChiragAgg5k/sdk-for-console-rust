use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum QuerySuggestionResource {
    #[serde(rename = "activities")]
    #[default]
    Activities,
    #[serde(rename = "activityevents")]
    ActivityEvents,
    #[serde(rename = "archives")]
    Archives,
    #[serde(rename = "credits")]
    Credits,
    #[serde(rename = "dnsrecords")]
    DnsRecords,
    #[serde(rename = "domains")]
    Domains,
    #[serde(rename = "invoices")]
    Invoices,
    #[serde(rename = "paymentmethods")]
    PaymentMethods,
    #[serde(rename = "policies")]
    Policies,
    #[serde(rename = "projects")]
    Projects,
    #[serde(rename = "restorations")]
    Restorations,
    #[serde(rename = "teamaggregations")]
    TeamAggregations,
    #[serde(rename = "teams")]
    Teams,
    #[serde(rename = "databases")]
    Databases,
    #[serde(rename = "tables")]
    Tables,
    #[serde(rename = "rows")]
    Rows,
    #[serde(rename = "schedules")]
    Schedules,
    #[serde(rename = "platforms")]
    Platforms,
    #[serde(rename = "keys")]
    Keys,
    #[serde(rename = "transfers")]
    Transfers,
    #[serde(rename = "webhooks")]
    Webhooks,
    #[serde(rename = "monitors")]
    Monitors,
    #[serde(rename = "monitoralerts")]
    MonitorAlerts,
    #[serde(rename = "escalations")]
    Escalations,
    #[serde(rename = "notifications")]
    Notifications,
    #[serde(rename = "certificates")]
    Certificates,
    #[serde(rename = "realtime")]
    Realtime,
    #[serde(rename = "rules")]
    Rules,
    #[serde(rename = "rulerecords")]
    RuleRecords,
    #[serde(rename = "installations")]
    Installations,
    #[serde(rename = "repositories")]
    Repositories,
    #[serde(rename = "vcscomments")]
    VcsComments,
    #[serde(rename = "vcscommentlocks")]
    VcsCommentLocks,
    #[serde(rename = "reports")]
    Reports,
    #[serde(rename = "insights")]
    Insights,
    #[serde(rename = "users")]
    Users,
    #[serde(rename = "cache")]
    Cache,
    #[serde(rename = "tokens")]
    Tokens,
    #[serde(rename = "authenticators")]
    Authenticators,
    #[serde(rename = "challenges")]
    Challenges,
    #[serde(rename = "sessions")]
    Sessions,
    #[serde(rename = "devices")]
    Devices,
    #[serde(rename = "identities")]
    Identities,
    #[serde(rename = "memberships")]
    Memberships,
    #[serde(rename = "buckets")]
    Buckets,
    #[serde(rename = "providers")]
    Providers,
    #[serde(rename = "messages")]
    Messages,
    #[serde(rename = "pushledger")]
    PushLedger,
    #[serde(rename = "topics")]
    Topics,
    #[serde(rename = "subscribers")]
    Subscribers,
    #[serde(rename = "targets")]
    Targets,
    #[serde(rename = "presencelogs")]
    PresenceLogs,
    #[serde(rename = "companies")]
    Companies,
    #[serde(rename = "billingaddresses")]
    BillingAddresses,
    #[serde(rename = "billingaggregations")]
    BillingAggregations,
    #[serde(rename = "billingaggregationresources")]
    BillingAggregationResources,
    #[serde(rename = "billingteamprojectaggregations")]
    BillingTeamProjectAggregations,
    #[serde(rename = "billingteamaggregations_v2")]
    BillingTeamAggregationsV2,
    #[serde(rename = "billingteamaggregationresources")]
    BillingTeamAggregationResources,
    #[serde(rename = "billinginvoices_v2")]
    BillingInvoicesV2,
    #[serde(rename = "billinginvoiceleases")]
    BillingInvoiceLeases,
    #[serde(rename = "billingaddons")]
    BillingAddons,
    #[serde(rename = "alerts")]
    Alerts,
    #[serde(rename = "payments")]
    Payments,
    #[serde(rename = "billingdiscounts")]
    BillingDiscounts,
    #[serde(rename = "resourcesdeleted")]
    ResourcesDeleted,
    #[serde(rename = "projectstints")]
    ProjectStints,
    #[serde(rename = "sources")]
    Sources,
    #[serde(rename = "deals")]
    Deals,
    #[serde(rename = "blocks")]
    Blocks,
    #[serde(rename = "threats")]
    Threats,
    #[serde(rename = "feedbacks")]
    Feedbacks,
    #[serde(rename = "disputes")]
    Disputes,
    #[serde(rename = "wafrules")]
    WafRules,
    #[serde(rename = "sh_installations")]
    ShInstallations,
    #[serde(rename = "migrationdatabases")]
    MigrationDatabases,
    #[serde(rename = "migrationprojects")]
    MigrationProjects,
    #[serde(rename = "affiliatelinks")]
    AffiliateLinks,
    #[serde(rename = "affiliatereferrals")]
    AffiliateReferrals,
    #[serde(rename = "affiliaterewards")]
    AffiliateRewards,
    #[serde(rename = "analyticssalts")]
    AnalyticsSalts,
    #[serde(rename = "apps")]
    Apps,
    #[serde(rename = "appsecrets")]
    AppSecrets,
    #[serde(rename = "appinstallations")]
    AppInstallations,
    #[serde(rename = "appkeys")]
    AppKeys,
    #[serde(rename = "oauth2grants")]
    Oauth2Grants,
    #[serde(rename = "oauth2consents")]
    Oauth2Consents,
    #[serde(rename = "oauth2tokens")]
    Oauth2Tokens,
    #[serde(rename = "ssoproviders")]
    SsoProviders,
    #[serde(rename = "ssodomains")]
    SsoDomains,
    #[serde(rename = "attributes")]
    Attributes,
    #[serde(rename = "indexes")]
    Indexes,
    #[serde(rename = "functions")]
    Functions,
    #[serde(rename = "sites")]
    Sites,
    #[serde(rename = "deployments")]
    Deployments,
    #[serde(rename = "variables")]
    Variables,
    #[serde(rename = "migrations")]
    Migrations,
    #[serde(rename = "resourcetokens")]
    ResourceTokens,
    #[serde(rename = "transactions")]
    Transactions,
    #[serde(rename = "transactionlogs")]
    TransactionLogs,
    #[serde(rename = "videos")]
    Videos,
    #[serde(rename = "videostimelines")]
    VideosTimelines,
    #[serde(rename = "videosrenditions")]
    VideosRenditions,
    #[serde(rename = "videosrenditionssegments")]
    VideosRenditionsSegments,
    #[serde(rename = "videosprofiles")]
    VideosProfiles,
    #[serde(rename = "videoscaptions")]
    VideosCaptions,
    #[serde(rename = "videoscaptionssegments")]
    VideosCaptionsSegments,
    #[serde(rename = "reviews")]
    Reviews,
    #[serde(rename = "reviewfindings")]
    ReviewFindings,
    #[serde(rename = "reviewlearnings")]
    ReviewLearnings,
    #[serde(rename = "reviewevents")]
    ReviewEvents,
    #[serde(rename = "reviewchats")]
    ReviewChats,
    #[serde(rename = "reviewusage")]
    ReviewUsage,
    #[serde(rename = "analyticsproperties")]
    AnalyticsProperties,
    #[serde(rename = "analyticsannotations")]
    AnalyticsAnnotations,
    #[serde(rename = "analyticsgoals")]
    AnalyticsGoals,
    #[serde(rename = "gatewayproviders")]
    GatewayProviders,
    #[serde(rename = "sandboxes")]
    Sandboxes,
    #[serde(rename = "dedicateddatabases")]
    DedicatedDatabases,
    #[serde(rename = "dedicateddatabaseconfigs")]
    DedicatedDatabaseConfigs,
    #[serde(rename = "dedicateddatabaseruntimes")]
    DedicatedDatabaseRuntimes,
    #[serde(rename = "dedicateddatabaseoperations")]
    DedicatedDatabaseOperations,
    #[serde(rename = "dedicateddatabasebackups")]
    DedicatedDatabaseBackups,
    #[serde(rename = "dedicateddatabaserestorations")]
    DedicatedDatabaseRestorations,
    #[serde(rename = "dedicateddatabasebranches")]
    DedicatedDatabaseBranches,
}

impl QuerySuggestionResource {
    /// Get the string value of the enum
    pub fn as_str(&self) -> &str {
        match self {
            QuerySuggestionResource::Activities => "activities",
            QuerySuggestionResource::ActivityEvents => "activityevents",
            QuerySuggestionResource::Archives => "archives",
            QuerySuggestionResource::Credits => "credits",
            QuerySuggestionResource::DnsRecords => "dnsrecords",
            QuerySuggestionResource::Domains => "domains",
            QuerySuggestionResource::Invoices => "invoices",
            QuerySuggestionResource::PaymentMethods => "paymentmethods",
            QuerySuggestionResource::Policies => "policies",
            QuerySuggestionResource::Projects => "projects",
            QuerySuggestionResource::Restorations => "restorations",
            QuerySuggestionResource::TeamAggregations => "teamaggregations",
            QuerySuggestionResource::Teams => "teams",
            QuerySuggestionResource::Databases => "databases",
            QuerySuggestionResource::Tables => "tables",
            QuerySuggestionResource::Rows => "rows",
            QuerySuggestionResource::Schedules => "schedules",
            QuerySuggestionResource::Platforms => "platforms",
            QuerySuggestionResource::Keys => "keys",
            QuerySuggestionResource::Transfers => "transfers",
            QuerySuggestionResource::Webhooks => "webhooks",
            QuerySuggestionResource::Monitors => "monitors",
            QuerySuggestionResource::MonitorAlerts => "monitoralerts",
            QuerySuggestionResource::Escalations => "escalations",
            QuerySuggestionResource::Notifications => "notifications",
            QuerySuggestionResource::Certificates => "certificates",
            QuerySuggestionResource::Realtime => "realtime",
            QuerySuggestionResource::Rules => "rules",
            QuerySuggestionResource::RuleRecords => "rulerecords",
            QuerySuggestionResource::Installations => "installations",
            QuerySuggestionResource::Repositories => "repositories",
            QuerySuggestionResource::VcsComments => "vcscomments",
            QuerySuggestionResource::VcsCommentLocks => "vcscommentlocks",
            QuerySuggestionResource::Reports => "reports",
            QuerySuggestionResource::Insights => "insights",
            QuerySuggestionResource::Users => "users",
            QuerySuggestionResource::Cache => "cache",
            QuerySuggestionResource::Tokens => "tokens",
            QuerySuggestionResource::Authenticators => "authenticators",
            QuerySuggestionResource::Challenges => "challenges",
            QuerySuggestionResource::Sessions => "sessions",
            QuerySuggestionResource::Devices => "devices",
            QuerySuggestionResource::Identities => "identities",
            QuerySuggestionResource::Memberships => "memberships",
            QuerySuggestionResource::Buckets => "buckets",
            QuerySuggestionResource::Providers => "providers",
            QuerySuggestionResource::Messages => "messages",
            QuerySuggestionResource::PushLedger => "pushledger",
            QuerySuggestionResource::Topics => "topics",
            QuerySuggestionResource::Subscribers => "subscribers",
            QuerySuggestionResource::Targets => "targets",
            QuerySuggestionResource::PresenceLogs => "presencelogs",
            QuerySuggestionResource::Companies => "companies",
            QuerySuggestionResource::BillingAddresses => "billingaddresses",
            QuerySuggestionResource::BillingAggregations => "billingaggregations",
            QuerySuggestionResource::BillingAggregationResources => "billingaggregationresources",
            QuerySuggestionResource::BillingTeamProjectAggregations => {
                "billingteamprojectaggregations"
            }
            QuerySuggestionResource::BillingTeamAggregationsV2 => "billingteamaggregations_v2",
            QuerySuggestionResource::BillingTeamAggregationResources => {
                "billingteamaggregationresources"
            }
            QuerySuggestionResource::BillingInvoicesV2 => "billinginvoices_v2",
            QuerySuggestionResource::BillingInvoiceLeases => "billinginvoiceleases",
            QuerySuggestionResource::BillingAddons => "billingaddons",
            QuerySuggestionResource::Alerts => "alerts",
            QuerySuggestionResource::Payments => "payments",
            QuerySuggestionResource::BillingDiscounts => "billingdiscounts",
            QuerySuggestionResource::ResourcesDeleted => "resourcesdeleted",
            QuerySuggestionResource::ProjectStints => "projectstints",
            QuerySuggestionResource::Sources => "sources",
            QuerySuggestionResource::Deals => "deals",
            QuerySuggestionResource::Blocks => "blocks",
            QuerySuggestionResource::Threats => "threats",
            QuerySuggestionResource::Feedbacks => "feedbacks",
            QuerySuggestionResource::Disputes => "disputes",
            QuerySuggestionResource::WafRules => "wafrules",
            QuerySuggestionResource::ShInstallations => "sh_installations",
            QuerySuggestionResource::MigrationDatabases => "migrationdatabases",
            QuerySuggestionResource::MigrationProjects => "migrationprojects",
            QuerySuggestionResource::AffiliateLinks => "affiliatelinks",
            QuerySuggestionResource::AffiliateReferrals => "affiliatereferrals",
            QuerySuggestionResource::AffiliateRewards => "affiliaterewards",
            QuerySuggestionResource::AnalyticsSalts => "analyticssalts",
            QuerySuggestionResource::Apps => "apps",
            QuerySuggestionResource::AppSecrets => "appsecrets",
            QuerySuggestionResource::AppInstallations => "appinstallations",
            QuerySuggestionResource::AppKeys => "appkeys",
            QuerySuggestionResource::Oauth2Grants => "oauth2grants",
            QuerySuggestionResource::Oauth2Consents => "oauth2consents",
            QuerySuggestionResource::Oauth2Tokens => "oauth2tokens",
            QuerySuggestionResource::SsoProviders => "ssoproviders",
            QuerySuggestionResource::SsoDomains => "ssodomains",
            QuerySuggestionResource::Attributes => "attributes",
            QuerySuggestionResource::Indexes => "indexes",
            QuerySuggestionResource::Functions => "functions",
            QuerySuggestionResource::Sites => "sites",
            QuerySuggestionResource::Deployments => "deployments",
            QuerySuggestionResource::Variables => "variables",
            QuerySuggestionResource::Migrations => "migrations",
            QuerySuggestionResource::ResourceTokens => "resourcetokens",
            QuerySuggestionResource::Transactions => "transactions",
            QuerySuggestionResource::TransactionLogs => "transactionlogs",
            QuerySuggestionResource::Videos => "videos",
            QuerySuggestionResource::VideosTimelines => "videostimelines",
            QuerySuggestionResource::VideosRenditions => "videosrenditions",
            QuerySuggestionResource::VideosRenditionsSegments => "videosrenditionssegments",
            QuerySuggestionResource::VideosProfiles => "videosprofiles",
            QuerySuggestionResource::VideosCaptions => "videoscaptions",
            QuerySuggestionResource::VideosCaptionsSegments => "videoscaptionssegments",
            QuerySuggestionResource::Reviews => "reviews",
            QuerySuggestionResource::ReviewFindings => "reviewfindings",
            QuerySuggestionResource::ReviewLearnings => "reviewlearnings",
            QuerySuggestionResource::ReviewEvents => "reviewevents",
            QuerySuggestionResource::ReviewChats => "reviewchats",
            QuerySuggestionResource::ReviewUsage => "reviewusage",
            QuerySuggestionResource::AnalyticsProperties => "analyticsproperties",
            QuerySuggestionResource::AnalyticsAnnotations => "analyticsannotations",
            QuerySuggestionResource::AnalyticsGoals => "analyticsgoals",
            QuerySuggestionResource::GatewayProviders => "gatewayproviders",
            QuerySuggestionResource::Sandboxes => "sandboxes",
            QuerySuggestionResource::DedicatedDatabases => "dedicateddatabases",
            QuerySuggestionResource::DedicatedDatabaseConfigs => "dedicateddatabaseconfigs",
            QuerySuggestionResource::DedicatedDatabaseRuntimes => "dedicateddatabaseruntimes",
            QuerySuggestionResource::DedicatedDatabaseOperations => "dedicateddatabaseoperations",
            QuerySuggestionResource::DedicatedDatabaseBackups => "dedicateddatabasebackups",
            QuerySuggestionResource::DedicatedDatabaseRestorations => {
                "dedicateddatabaserestorations"
            }
            QuerySuggestionResource::DedicatedDatabaseBranches => "dedicateddatabasebranches",
        }
    }
}

impl std::fmt::Display for QuerySuggestionResource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
