//! Interface language: English and Persian. Every string lives in one table so a missing
//! translation is caught by the tests instead of by a user.

use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Lang {
    #[default]
    En,
    Fa,
}

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::En, Lang::Fa];

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Fa => "fa",
        }
    }

    pub fn from_code(code: &str) -> Lang {
        match code {
            "fa" | "fa-IR" | "persian" => Lang::Fa,
            _ => Lang::En,
        }
    }

    /// The language's own name, shown in the language picker.
    pub fn native_name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Fa => "فارسی",
        }
    }

    pub fn is_rtl(self) -> bool {
        matches!(self, Lang::Fa)
    }
}

/// (key, English, Persian)
type Row = (&'static str, &'static str, &'static str);

pub(crate) const TABLE: &[Row] = &[
    // — App & navigation
    ("app.name", "Hive", "Hive"),
    ("app.tagline", "Local development environment", "محیط توسعه محلی"),
    ("nav.dashboard", "Dashboard", "داشبورد"),
    ("nav.projects", "Projects", "پروژه‌ها"),
    ("nav.runtimes", "Runtimes", "محیط‌های اجرا"),
    ("nav.docker", "Docker", "داکر"),
    ("nav.tunnel", "Tunnels", "تونل‌ها"),
    ("nav.settings", "Settings", "تنظیمات"),
    // — Common
    ("c.start", "Start", "شروع"),
    ("c.stop", "Stop", "توقف"),
    ("c.restart", "Restart", "راه‌اندازی مجدد"),
    ("c.open_browser", "Open in browser", "باز کردن در مرورگر"),
    ("c.open_folder", "Open folder", "باز کردن پوشه"),
    ("c.delete", "Delete", "حذف"),
    ("c.cancel", "Cancel", "انصراف"),
    ("c.create", "Create", "ایجاد"),
    ("c.back", "Back", "بازگشت"),
    ("c.next", "Next", "بعدی"),
    ("c.save", "Save", "ذخیره"),
    ("c.close", "Close", "بستن"),
    ("c.refresh", "Refresh", "بازخوانی"),
    ("c.copy", "Copy", "کپی"),
    ("c.clear", "Clear", "پاک کردن"),
    ("c.loading", "Loading…", "در حال بارگذاری…"),
    ("c.working", "Working…", "در حال انجام…"),
    ("c.search", "Search", "جستجو"),
    ("c.install", "Install", "نصب"),
    ("c.uninstall", "Uninstall", "حذف نصب"),
    ("c.installed", "Installed", "نصب شده"),
    ("c.not_installed", "Not installed", "نصب نشده"),
    ("c.version", "Version", "نسخه"),
    ("c.path", "Path", "مسیر"),
    ("c.port", "Port", "پورت"),
    ("c.status", "Status", "وضعیت"),
    ("c.logs", "Logs", "گزارش‌ها"),
    ("c.name", "Name", "نام"),
    ("c.type", "Type", "نوع"),
    ("c.browse", "Browse…", "انتخاب…"),
    ("c.running", "Running", "در حال اجرا"),
    ("c.stopped", "Stopped", "متوقف"),
    ("c.error", "Error", "خطا"),
    ("c.done", "Done", "انجام شد"),
    ("c.none", "None", "هیچ‌کدام"),
    ("c.yes", "Yes", "بله"),
    ("c.no", "No", "خیر"),
    ("c.all", "All", "همه"),
    ("c.copied", "Copied to clipboard", "در کلیپ‌بورد کپی شد"),
    ("c.details", "Details", "جزئیات"),
    ("c.overview", "Overview", "نمای کلی"),
    ("c.url", "Address", "نشانی"),
    ("c.host", "Host", "میزبان"),
    // — Dashboard
    ("dash.welcome", "Welcome back", "خوش آمدید"),
    ("dash.subtitle", "Everything running on this machine, at a glance.", "همه‌ی آنچه روی این رایانه در حال اجراست، در یک نگاه."),
    ("dash.projects", "Projects", "پروژه‌ها"),
    ("dash.servers", "Running servers", "سرورهای فعال"),
    ("dash.containers", "Containers", "کانتینرها"),
    ("dash.tunnels", "Active tunnels", "تونل‌های فعال"),
    ("dash.running_now", "Running now", "در حال اجرا"),
    ("dash.nothing_running", "No server is running. Start a project to see it here.", "هیچ سروری در حال اجرا نیست. یک پروژه را اجرا کنید تا اینجا دیده شود."),
    ("dash.recent", "Recent projects", "پروژه‌های اخیر"),
    ("dash.no_projects", "You have no projects yet.", "هنوز پروژه‌ای ندارید."),
    ("dash.create_first", "Create your first project", "اولین پروژه‌ی خود را بسازید"),
    ("dash.environment", "Environment", "محیط"),
    ("dash.view_all", "View all", "مشاهده‌ی همه"),
    // — Projects
    ("proj.title", "Projects", "پروژه‌ها"),
    ("proj.new", "New project", "پروژه‌ی جدید"),
    ("proj.search", "Search projects…", "جستجوی پروژه‌ها…"),
    ("proj.empty", "No projects match.", "پروژه‌ای پیدا نشد."),
    ("proj.missing", "Folder not found", "پوشه پیدا نشد"),
    ("proj.delete_title", "Delete project", "حذف پروژه"),
    ("proj.delete_body", "This removes the project from Hive.", "پروژه از Hive حذف می‌شود."),
    ("proj.delete_files", "Also delete the project files from disk", "فایل‌های پروژه نیز از دیسک حذف شوند"),
    ("proj.not_found", "Project not found.", "پروژه پیدا نشد."),
    ("proj.server", "Dev server", "سرور توسعه"),
    ("proj.server_off", "The server is not running.", "سرور در حال اجرا نیست."),
    ("proj.server_log", "Server log", "گزارش سرور"),
    ("proj.no_log", "No log output yet.", "هنوز خروجی‌ای ثبت نشده است."),
    ("proj.info", "Project", "پروژه"),
    ("proj.created", "Created", "ساخته شده"),
    ("proj.entry", "Entry point", "نقطه‌ی ورود"),
    ("proj.pm", "Package manager", "مدیر بسته"),
    ("proj.started", "Started", "شروع شده"),
    ("proj.pid", "Process", "پردازه"),
    ("proj.start_failed", "Could not start the server", "اجرای سرور ممکن نشد"),
    // — Project types
    ("type.laravel", "Laravel", "لاراول"),
    ("type.php", "PHP", "PHP"),
    ("type.wordpress", "WordPress", "وردپرس"),
    ("type.nodejs", "Node.js", "Node.js"),
    ("type.nextjs", "Next.js", "Next.js"),
    ("type.react", "React", "React"),
    ("type.vite", "Vite", "Vite"),
    ("type.vue", "Vue", "Vue"),
    ("type.static", "Static site", "سایت ایستا"),
    ("type.unknown", "Unknown", "نامشخص"),
    ("type.laravel.desc", "Full-stack PHP framework with Artisan, queues and Eloquent.", "فریم‌ورک کامل PHP با Artisan، صف و Eloquent."),
    ("type.php.desc", "Plain PHP project with Composer and a built-in server.", "پروژه‌ی ساده‌ی PHP با Composer و سرور داخلی."),
    ("type.wordpress.desc", "WordPress site with a ready database and admin account.", "سایت وردپرس با پایگاه داده و حساب مدیر آماده."),
    ("type.nodejs.desc", "Node.js application with your package manager of choice.", "برنامه‌ی Node.js با مدیر بسته‌ی دلخواه."),
    ("type.nextjs.desc", "React framework with server rendering and routing.", "فریم‌ورک React با رندر سمت سرور و مسیریابی."),
    ("type.react.desc", "React single-page app.", "برنامه‌ی تک‌صفحه‌ای React."),
    ("type.vite.desc", "Fast front-end tooling with many starter templates.", "ابزار سریع فرانت‌اند با قالب‌های آماده‌ی فراوان."),
    ("type.vue.desc", "Progressive JavaScript framework.", "فریم‌ورک پیشرونده‌ی جاوااسکریپت."),
    ("type.static.desc", "HTML, CSS and JavaScript served as plain files.", "HTML، CSS و جاوااسکریپت به‌صورت فایل ساده."),
    // — Create project
    ("new.title", "New project", "پروژه‌ی جدید"),
    ("new.choose", "Choose what you want to build", "انتخاب کنید چه چیزی می‌سازید"),
    ("new.details", "Project details", "مشخصات پروژه"),
    ("new.name", "Project name", "نام پروژه"),
    ("new.location", "Location", "محل ذخیره"),
    ("new.location_hint", "A folder named after the project is created here.", "یک پوشه به نام پروژه در این مسیر ساخته می‌شود."),
    ("new.pm", "Package manager", "مدیر بسته"),
    ("new.template", "Template", "قالب"),
    ("new.install_deps", "Install dependencies", "نصب وابستگی‌ها"),
    ("new.port", "Port", "پورت"),
    ("new.description", "Description", "توضیحات"),
    ("new.php_version", "PHP version", "نسخه‌ی PHP"),
    ("new.entry", "Entry point", "نقطه‌ی ورود"),
    ("new.vendor", "Vendor", "ونداور"),
    ("new.package", "Package", "بسته"),
    ("new.namespace", "Namespace", "فضای نام"),
    ("new.framework", "Framework", "چارچوب"),
    ("new.site_title", "Site title", "عنوان سایت"),
    ("new.admin_user", "Admin username", "نام کاربری مدیر"),
    ("new.admin_pass", "Admin password", "گذرواژه‌ی مدیر"),
    ("new.admin_email", "Admin email", "ایمیل مدیر"),
    ("new.db_name", "Database name", "نام پایگاه داده"),
    ("new.db_user", "Database user", "کاربر پایگاه داده"),
    ("new.db_pass", "Database password", "گذرواژه‌ی پایگاه داده"),
    ("new.db_host", "Database host", "میزبان پایگاه داده"),
    ("new.css", "Create style.css", "ساخت style.css"),
    ("new.js", "Create script.js", "ساخت script.js"),
    ("new.creating", "Creating project…", "در حال ساخت پروژه…"),
    ("new.created", "Project created", "پروژه ساخته شد"),
    ("new.failed", "Project creation failed", "ساخت پروژه ناموفق بود"),
    ("new.open_project", "Open project", "باز کردن پروژه"),
    ("new.name_required", "Enter a project name.", "نام پروژه را وارد کنید."),
    ("new.name_invalid", "Use letters, digits, dashes and underscores only.", "فقط از حروف، ارقام، خط تیره و زیرخط استفاده کنید."),
    ("new.path_required", "Choose a location.", "یک محل ذخیره انتخاب کنید."),
    ("new.exists", "A project with this name already exists here.", "پروژه‌ای با این نام در این مسیر وجود دارد."),
    // — Runtimes
    ("rt.title", "Runtimes", "محیط‌های اجرا"),
    ("rt.subtitle", "Languages and tools Hive uses to run your projects.", "زبان‌ها و ابزارهایی که Hive برای اجرای پروژه‌ها به کار می‌برد."),
    ("rt.php", "PHP", "PHP"),
    ("rt.node", "Node.js", "Node.js"),
    ("rt.composer", "Composer", "Composer"),
    ("rt.system", "On this system", "روی این سیستم"),
    ("rt.hive_managed", "Managed by Hive", "مدیریت‌شده توسط Hive"),
    ("rt.not_found", "Not found on this system", "روی این سیستم پیدا نشد"),
    ("rt.installed_versions", "Versions installed by Hive", "نسخه‌های نصب‌شده توسط Hive"),
    ("rt.none_installed", "Hive has not installed any version yet.", "Hive هنوز نسخه‌ای نصب نکرده است."),
    // — Docker
    ("dk.title", "Docker", "داکر"),
    ("dk.subtitle", "Containers and images on this machine.", "کانتینرها و ایمیج‌های این رایانه."),
    ("dk.not_installed", "Docker is not installed.", "داکر نصب نشده است."),
    ("dk.daemon_off", "Docker is installed but its daemon is not running.", "داکر نصب است اما سرویس آن اجرا نیست."),
    ("dk.containers", "Containers", "کانتینرها"),
    ("dk.images", "Images", "ایمیج‌ها"),
    ("dk.no_containers", "No containers.", "کانتینری وجود ندارد."),
    ("dk.no_images", "No images.", "ایمیجی وجود ندارد."),
    ("dk.show_all", "Show stopped containers", "نمایش کانتینرهای متوقف"),
    ("dk.image", "Image", "ایمیج"),
    ("dk.ports", "Ports", "پورت‌ها"),
    ("dk.size", "Size", "حجم"),
    ("dk.remove", "Remove", "حذف"),
    ("dk.install_url", "Open the install page", "باز کردن صفحه‌ی نصب"),
    ("dk.compose", "Compose", "Compose"),
    // — Tunnels
    ("tn.title", "Tunnels", "تونل‌ها"),
    ("tn.subtitle", "Share a local project on a public address.", "یک پروژه‌ی محلی را روی نشانی عمومی به اشتراک بگذارید."),
    ("tn.cloudflared", "Cloudflare tunnel client", "کلاینت تونل Cloudflare"),
    ("tn.cf_missing", "cloudflared is not installed.", "cloudflared نصب نشده است."),
    ("tn.cf_install", "Install cloudflared", "نصب cloudflared"),
    ("tn.active", "Active tunnels", "تونل‌های فعال"),
    ("tn.none_active", "No tunnel is active.", "تونلی فعال نیست."),
    ("tn.start", "Start a quick tunnel", "شروع تونل سریع"),
    ("tn.pick_project", "Pick a running project", "یک پروژه‌ی در حال اجرا را انتخاب کنید"),
    ("tn.no_running", "Start a project first to share it.", "برای اشتراک‌گذاری، ابتدا یک پروژه را اجرا کنید."),
    ("tn.public_url", "Public address", "نشانی عمومی"),
    ("tn.history", "History", "تاریخچه"),
    ("tn.stop_all", "Stop all", "توقف همه"),
    ("tn.starting", "Starting…", "در حال شروع…"),
    // — Settings
    ("st.title", "Settings", "تنظیمات"),
    ("st.appearance", "Appearance", "ظاهر"),
    ("st.language", "Language", "زبان"),
    ("st.theme", "Theme", "پوسته"),
    ("st.theme_dark", "Dark", "تیره"),
    ("st.theme_light", "Light", "روشن"),
    ("st.theme_system", "System", "سیستم"),
    ("st.workspace", "Workspace", "فضای کار"),
    ("st.projects_dir", "Default projects folder", "پوشه‌ی پیش‌فرض پروژه‌ها"),
    ("st.behavior", "Behavior", "رفتار"),
    ("st.autostart", "Start Hive when I sign in", "اجرای Hive هنگام ورود به سیستم"),
    ("st.about", "About", "درباره"),
    ("st.about_text", "Hive is a local development manager written in Rust with the Rune framework.", "Hive یک مدیر محیط توسعه‌ی محلی است که با Rust و فریم‌ورک Rune نوشته شده است."),
    ("st.data_dir", "Data folder", "پوشه‌ی داده‌ها"),
    ("st.saved", "Settings saved", "تنظیمات ذخیره شد"),
    // — Onboarding
    ("ob.welcome", "Welcome to Hive", "به Hive خوش آمدید"),
    ("ob.intro", "Create, run and share your local projects from one calm place.", "پروژه‌های محلی‌تان را از یک‌جا بسازید، اجرا کنید و به اشتراک بگذارید."),
    ("ob.language", "Choose your language", "زبان خود را انتخاب کنید"),
    ("ob.folder", "Where should new projects live?", "پروژه‌های جدید کجا ذخیره شوند؟"),
    ("ob.start", "Get started", "شروع کنید"),
    // — Notices
    ("n.started", "Server started", "سرور شروع شد"),
    ("n.stopped", "Server stopped", "سرور متوقف شد"),
    ("n.deleted", "Project deleted", "پروژه حذف شد"),
    ("n.failed", "Something went wrong", "مشکلی پیش آمد"),
];

fn index() -> &'static HashMap<&'static str, (&'static str, &'static str)> {
    static INDEX: OnceLock<HashMap<&'static str, (&'static str, &'static str)>> = OnceLock::new();
    INDEX.get_or_init(|| TABLE.iter().map(|&(k, en, fa)| (k, (en, fa))).collect())
}

/// The string for `key` in `lang`. An unknown key returns the key itself so the gap is visible.
pub fn tr(lang: Lang, key: &'static str) -> &'static str {
    match index().get(key) {
        Some(&(en, fa)) => match lang {
            Lang::En => en,
            Lang::Fa => fa,
        },
        None => key,
    }
}

/// Replace the language's digits with Persian digits when the language is Persian.
pub fn digits(lang: Lang, s: &str) -> String {
    if lang != Lang::Fa {
        return s.to_string();
    }
    s.chars()
        .map(|c| match c {
            '0'..='9' => char::from_u32('۰' as u32 + (c as u32 - '0' as u32)).unwrap_or(c),
            _ => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_is_unique_and_translated() {
        let mut seen = std::collections::HashSet::new();
        for &(key, en, fa) in TABLE {
            assert!(seen.insert(key), "duplicate key {key}");
            assert!(!en.trim().is_empty(), "empty English for {key}");
            assert!(!fa.trim().is_empty(), "empty Persian for {key}");
        }
    }

    #[test]
    fn persian_digits() {
        assert_eq!(digits(Lang::Fa, "Port 8080"), "Port ۸۰۸۰");
        assert_eq!(digits(Lang::En, "8080"), "8080");
    }

    #[test]
    fn unknown_key_is_returned() {
        assert_eq!(tr(Lang::En, "no.such.key"), "no.such.key");
    }
}
