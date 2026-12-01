use laravel::config::Section;
use serde::Serialize;

/// Conference branding, the one place to rebrand the app for your event.
/// Defaults are the RubyConf Austria 2026 settings the app was built for.
#[derive(Debug, Clone, Section, Serialize)]
pub struct Conference {
    /// Full event name, used in page titles and the header.
    #[env("CONFERENCE_NAME", default = "RubyConf Austria 2026")]
    pub name: String,

    /// Short name, used for the PWA application name.
    #[env("CONFERENCE_SHORT_NAME", default = "RubyConf Treasure Hunt")]
    pub short_name: String,

    /// Shown on the landing page hero: "Hunt for treasure across <city>."
    #[env("CONFERENCE_CITY", default = "Vienna")]
    pub city: String,

    /// Event dates as displayed on the landing page badge.
    #[env("CONFERENCE_DATES", default = "May 29–31, 2026")]
    pub dates: String,

    /// Primary theme color (hex), used for the PWA theme-color meta tag.
    #[env("CONFERENCE_THEME_COLOR", default = "#e30818")]
    pub theme_color: String,

    /// Logo under public/, shown in the top-left nav. Empty to show the short name instead.
    #[env("CONFERENCE_LOGO", default = "/images/rubyconf_logo.svg")]
    pub logo: String,

    /// Public URL of the event website.
    #[env("CONFERENCE_WEBSITE_URL", default = "https://rubyconf.at")]
    pub website_url: String,

    /// Support email shown on the contact and error pages.
    #[env("CONFERENCE_CONTACT_EMAIL", default = "info@rubyconf.at")]
    pub contact_email: String,
}
