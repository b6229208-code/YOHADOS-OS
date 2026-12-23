#include "YohadosSystemBackend.hpp"

#include <QDateTime>
#include <QDirIterator>
#include <QFileInfo>
#include <QRegularExpression>
#include <QSet>
#include <QStandardPaths>
#include <QStorageInfo>
#include <QTextStream>
#include <algorithm>
#ifdef Q_OS_UNIX
#include <unistd.h>
#endif

namespace {

int geteuid_safe() {
#ifdef Q_OS_UNIX
    return static_cast<int>(::geteuid());
#else
    return 1000;
#endif
}

QMap<QString, QMap<QString, QString>> englishDict() {
    return {
        {QStringLiteral("desktop"),
         {{QStringLiteral("launcher"), QStringLiteral("Applications")},
          {QStringLiteral("search_placeholder"), QStringLiteral("Search installed applications...")},
          {QStringLiteral("workspaces"), QStringLiteral("Workspaces")},
          {QStringLiteral("quick_settings"), QStringLiteral("Quick Settings")},
          {QStringLiteral("notifications"), QStringLiteral("Notifications")},
          {QStringLiteral("lock"), QStringLiteral("Lock Screen")},
          {QStringLiteral("logout"), QStringLiteral("Log Out")},
          {QStringLiteral("reboot"), QStringLiteral("Reboot")},
          {QStringLiteral("poweroff"), QStringLiteral("Power Off")},
          {QStringLiteral("high_contrast"), QStringLiteral("High Contrast")},
          {QStringLiteral("font_scale"), QStringLiteral("Text Size")},
          {QStringLiteral("language_toggle"), QString::fromUtf8("العربية (RTL)")}}},
        {QStringLiteral("software_center"),
         {{QStringLiteral("title"), QStringLiteral("YOHADOS Software Center")},
          {QStringLiteral("sync"), QStringLiteral("Sync Signed Repositories")},
          {QStringLiteral("install"), QStringLiteral("Install")},
          {QStringLiteral("remove"), QStringLiteral("Remove")},
          {QStringLiteral("upgrade_all"), QStringLiteral("Upgrade All")},
          {QStringLiteral("verified_sig"), QStringLiteral("Ed25519 Signature Verified")},
          {QStringLiteral("sec_warning"),
           QStringLiteral("WARNING: Authorized administrative & defensive use only. Never target external networks without explicit permission.")}}},
        {QStringLiteral("installer"),
         {{QStringLiteral("title"), QStringLiteral("YOHADOS OS 1.0 Graphical Installer")},
          {QStringLiteral("confirm_warning"),
           QStringLiteral("DESTRUCTIVE OPERATION: Confirm exact target disk before formatting.")},
          {QStringLiteral("next"), QStringLiteral("Next")},
          {QStringLiteral("back"), QStringLiteral("Back")},
          {QStringLiteral("install_now"), QStringLiteral("Confirm & Install YOHADOS OS")}}}
    };
}

QMap<QString, QMap<QString, QString>> arabicDict() {
    return {
        {QStringLiteral("desktop"),
         {{QStringLiteral("launcher"), QString::fromUtf8("التطبيقات")},
          {QStringLiteral("search_placeholder"), QString::fromUtf8("ابحث في التطبيقات المثبتة...")},
          {QStringLiteral("workspaces"), QString::fromUtf8("مساحات العمل")},
          {QStringLiteral("quick_settings"), QString::fromUtf8("الإعدادات السريعة")},
          {QStringLiteral("notifications"), QString::fromUtf8("الإشعارات")},
          {QStringLiteral("lock"), QString::fromUtf8("قفل الشاشة")},
          {QStringLiteral("logout"), QString::fromUtf8("تسجيل الخروج")},
          {QStringLiteral("reboot"), QString::fromUtf8("إعادة التشغيل")},
          {QStringLiteral("poweroff"), QString::fromUtf8("إيقاف التشغيل")},
          {QStringLiteral("high_contrast"), QString::fromUtf8("تباين عالٍ")},
          {QStringLiteral("font_scale"), QString::fromUtf8("حجم النص")},
          {QStringLiteral("language_toggle"), QStringLiteral("English (LTR)")}}},
        {QStringLiteral("software_center"),
         {{QStringLiteral("title"), QString::fromUtf8("مركز برامج يوهادوس (YOHADOS)")},
          {QStringLiteral("sync"), QString::fromUtf8("مزامنة المستودعات الموقعة رقمياً")},
          {QStringLiteral("install"), QString::fromUtf8("تثبيت")},
          {QStringLiteral("remove"), QString::fromUtf8("إزالة")},
          {QStringLiteral("upgrade_all"), QString::fromUtf8("تحديث الكل")},
          {QStringLiteral("verified_sig"), QString::fromUtf8("تم التحقق من توقيع Ed25519")},
          {QStringLiteral("sec_warning"),
           QString::fromUtf8("تحذير: للاستخدام الإداري والدفاعي المصرح به فقط. يُمنع فحص الأنظمة الخارجية دون إذن صريح.")}}},
        {QStringLiteral("installer"),
         {{QStringLiteral("title"), QString::fromUtf8("مثبّت نظام YOHADOS OS 1.0 الرسومي")},
          {QStringLiteral("confirm_warning"),
           QString::fromUtf8("عملية تهيئة كاملة: يرجى التحقق بدقة من القرص المستهدف قبل المتابعة.")},
          {QStringLiteral("next"), QString::fromUtf8("التالي")},
          {QStringLiteral("back"), QString::fromUtf8("السابق")},
          {QStringLiteral("install_now"), QString::fromUtf8("تأكيد وتثبيت نظام YOHADOS OS")}}}
    };
}

QString readTrimmedFile(const QString& path) {
    QFile f(path);
    if (!f.open(QIODevice::ReadOnly | QIODevice::Text)) {
        return QString();
    }
    return QString::fromUtf8(f.readAll()).trimmed();
}

} // namespace

YohadosSystemBackend::YohadosSystemBackend(const QString& configPath, QObject* parent)
    : QObject(parent) {
    if (!configPath.isEmpty()) {
        m_configPath = configPath;
    } else {
        const QString base = QStandardPaths::writableLocation(QStandardPaths::ConfigLocation);
        m_configPath = base + QStringLiteral("/yohados/desktop-settings.json");
    }
    loadSettings();
}

void YohadosSystemBackend::setLanguage(const QString& lang) {
    const QString norm = (lang == QStringLiteral("ar")) ? QStringLiteral("ar") : QStringLiteral("en");
    if (m_language != norm) {
        m_language = norm;
        saveSettings();
        emit settingsChanged();
    }
}

void YohadosSystemBackend::setTheme(const QString& t) {
    if (m_theme != t && !t.isEmpty()) {
        m_theme = t;
        saveSettings();
        emit settingsChanged();
    }
}

void YohadosSystemBackend::setHighContrast(bool hc) {
    if (m_highContrast != hc) {
        m_highContrast = hc;
        saveSettings();
        emit settingsChanged();
    }
}

void YohadosSystemBackend::setFontScale(double scale) {
    const double clamped = std::clamp(scale, 0.85, 1.75);
    if (qAbs(m_fontScale - clamped) > 0.001) {
        m_fontScale = clamped;
        saveSettings();
        emit settingsChanged();
    }
}

void YohadosSystemBackend::setWallpaper(const QString& wp) {
    if (m_wallpaper != wp && !wp.isEmpty()) {
        m_wallpaper = wp;
        saveSettings();
        emit settingsChanged();
    }
}

void YohadosSystemBackend::setActiveWorkspace(int ws) {
    const int clamped = std::clamp(ws, 1, 4);
    if (m_activeWorkspace != clamped) {
        m_activeWorkspace = clamped;
        emit workspaceChanged();
    }
}

void YohadosSystemBackend::setScreenLocked(bool locked) {
    if (m_screenLocked != locked) {
        m_screenLocked = locked;
        emit lockChanged();
    }
}

QString YohadosSystemBackend::trKey(const QString& section, const QString& key) const {
    const auto dict = isRtl() ? arabicDict() : englishDict();
    return dict.value(section).value(key, key);
}

void YohadosSystemBackend::loadSettings() {
    QFile f(m_configPath);
    if (!f.exists() || !f.open(QIODevice::ReadOnly)) {
        return;
    }
    const auto doc = QJsonDocument::fromJson(f.readAll());
    if (!doc.isObject()) {
        return;
    }
    const auto obj = doc.object();
    m_language = obj.value(QStringLiteral("language")).toString(QStringLiteral("en"));
    m_theme = obj.value(QStringLiteral("theme")).toString(QStringLiteral("yohados-dark"));
    m_highContrast = obj.value(QStringLiteral("highContrast")).toBool(false);
    m_fontScale = std::clamp(obj.value(QStringLiteral("fontScale")).toDouble(1.0), 0.85, 1.75);
    m_wallpaper = obj.value(QStringLiteral("wallpaper")).toString(m_wallpaper);
}

void YohadosSystemBackend::saveSettings() const {
    QFileInfo fi(m_configPath);
    QDir().mkpath(fi.absolutePath());
    QJsonObject obj;
    obj[QStringLiteral("language")] = m_language;
    obj[QStringLiteral("theme")] = m_theme;
    obj[QStringLiteral("highContrast")] = m_highContrast;
    obj[QStringLiteral("fontScale")] = m_fontScale;
    obj[QStringLiteral("wallpaper")] = m_wallpaper;

    QFile f(m_configPath);
    if (f.open(QIODevice::WriteOnly | QIODevice::Truncate)) {
        f.write(QJsonDocument(obj).toJson(QJsonDocument::Indented));
    }
}

QVariantMap YohadosSystemBackend::readSystemMetrics() {
    QVariantMap out;
    out[QStringLiteral("kernel")] = readTrimmedFile(QStringLiteral("/proc/sys/kernel/osrelease"));
    out[QStringLiteral("hostname")] = readTrimmedFile(QStringLiteral("/proc/sys/kernel/hostname"));

    // CPU model from /proc/cpuinfo (use readAll() because procfs virtual files report size 0)
    QString cpuModel = QStringLiteral("Unknown CPU");
    QFile cpuInfo(QStringLiteral("/proc/cpuinfo"));
    if (cpuInfo.open(QIODevice::ReadOnly | QIODevice::Text)) {
        const QStringList lines = QString::fromUtf8(cpuInfo.readAll()).split(QLatin1Char('\n'));
        for (const QString& line : lines) {
            if (line.startsWith(QStringLiteral("model name")) || line.startsWith(QStringLiteral("Model"))) {
                const int colon = line.indexOf(QLatin1Char(':'));
                if (colon > 0) {
                    cpuModel = line.mid(colon + 1).trimmed();
                    break;
                }
            }
        }
    }
    out[QStringLiteral("cpuModel")] = cpuModel;

    // CPU usage delta from /proc/stat
    double cpuPercent = 0.0;
    QFile statFile(QStringLiteral("/proc/stat"));
    if (statFile.open(QIODevice::ReadOnly | QIODevice::Text)) {
        const QString first = QString::fromUtf8(statFile.readAll()).split(QLatin1Char('\n')).value(0).simplified();
        const QStringList parts = first.split(QLatin1Char(' '));
        if (parts.size() >= 5 && parts[0] == QStringLiteral("cpu")) {
            quint64 total = 0;
            for (int i = 1; i < parts.size(); ++i) {
                total += parts[i].toULongLong();
            }
            const quint64 idle = parts[4].toULongLong() + (parts.size() > 5 ? parts[5].toULongLong() : 0ULL);
            if (m_prevCpuTotal > 0 && total > m_prevCpuTotal) {
                const quint64 dTotal = total - m_prevCpuTotal;
                const quint64 dIdle = idle - m_prevCpuIdle;
                cpuPercent = 100.0 * double(dTotal - dIdle) / double(dTotal);
            }
            m_prevCpuTotal = total;
            m_prevCpuIdle = idle;
        }
    }
    out[QStringLiteral("cpuPercent")] = QString::number(cpuPercent, 'f', 1).toDouble();

    // Memory & Swap from /proc/meminfo (use readAll() for procfs virtual file)
    qint64 memTotalKiB = 0, memAvailKiB = 0, swapTotalKiB = 0, swapFreeKiB = 0;
    QFile memFile(QStringLiteral("/proc/meminfo"));
    if (memFile.open(QIODevice::ReadOnly | QIODevice::Text)) {
        const QStringList lines = QString::fromUtf8(memFile.readAll()).split(QLatin1Char('\n'));
        for (const QString& rawLine : lines) {
            const QString line = rawLine.simplified();
            const QStringList p = line.split(QLatin1Char(' '));
            if (p.size() >= 2) {
                if (p[0] == QStringLiteral("MemTotal:")) memTotalKiB = p[1].toLongLong();
                else if (p[0] == QStringLiteral("MemAvailable:")) memAvailKiB = p[1].toLongLong();
                else if (p[0] == QStringLiteral("SwapTotal:")) swapTotalKiB = p[1].toLongLong();
                else if (p[0] == QStringLiteral("SwapFree:")) swapFreeKiB = p[1].toLongLong();
            }
        }
    }
    out[QStringLiteral("memTotalMiB")] = memTotalKiB / 1024;
    out[QStringLiteral("memUsedMiB")] = std::max<qint64>(0, (memTotalKiB - memAvailKiB) / 1024);
    out[QStringLiteral("memAvailableMiB")] = memAvailKiB / 1024;
    out[QStringLiteral("swapTotalMiB")] = swapTotalKiB / 1024;
    out[QStringLiteral("swapUsedMiB")] = std::max<qint64>(0, (swapTotalKiB - swapFreeKiB) / 1024);

    // Honest Thermal Sensor inspection (/sys/class/hwmon) — NEVER fabricate temperatures
    QString tempReport = QStringLiteral("Unavailable (no hwmon sensor exposed)");
    QDir hwmonDir(QStringLiteral("/sys/class/hwmon"));
    if (hwmonDir.exists()) {
        const auto entries = hwmonDir.entryList(QDir::Dirs | QDir::NoDotAndDotDot);
        for (const QString& hw : entries) {
            const QString raw = readTrimmedFile(hwmonDir.filePath(hw + QStringLiteral("/temp1_input")));
            if (!raw.isEmpty()) {
                bool ok = false;
                const double milliC = raw.toDouble(&ok);
                if (ok && milliC > 0) {
                    tempReport = QStringLiteral("%1 °C").arg(QString::number(milliC / 1000.0, 'f', 1));
                    break;
                }
            }
        }
    }
    out[QStringLiteral("temperature")] = tempReport;

    // Honest Backlight inspection (/sys/class/backlight)
    QDir blDir(QStringLiteral("/sys/class/backlight"));
    const bool hasBacklight = blDir.exists() && !blDir.entryList(QDir::Dirs | QDir::NoDotAndDotDot).isEmpty();
    out[QStringLiteral("brightnessSupported")] = hasBacklight;

    // Honest DRM GPU inspection (/sys/class/drm)
    QDir drmDir(QStringLiteral("/sys/class/drm"));
    QStringList cards;
    if (drmDir.exists()) {
        for (const QString& e : drmDir.entryList(QDir::Dirs | QDir::NoDotAndDotDot)) {
            if (e.startsWith(QStringLiteral("card")) && !e.contains(QLatin1Char('-'))) {
                cards.append(e);
            }
        }
    }
    out[QStringLiteral("drmDevices")] = cards.isEmpty() ? QStringLiteral("None / Headless") : cards.join(QStringLiteral(", "));
    return out;
}

QVariantList YohadosSystemBackend::scanDesktopApplications(const QString& filter) const {
    QVariantList apps;
    const QStringList dirs = {
        QStringLiteral("/usr/local/share/applications"),
        QStringLiteral("/usr/share/applications")
    };
    const QString q = filter.trimmed().toLower();
    QSet<QString> seen;

    for (const QString& d : dirs) {
        QDir dir(d);
        if (!dir.exists()) continue;
        for (const QString& fname : dir.entryList({QStringLiteral("*.desktop")}, QDir::Files)) {
            if (seen.contains(fname)) continue;
            QFile f(dir.filePath(fname));
            if (!f.open(QIODevice::ReadOnly | QIODevice::Text)) continue;

            QString name, nameAr, execCmd, comment, categories;
            bool noDisplay = false;
            while (!f.atEnd()) {
                const QString line = QString::fromUtf8(f.readLine()).trimmed();
                if (line.startsWith(QStringLiteral("Name=")) && name.isEmpty()) name = line.mid(5);
                else if (line.startsWith(QStringLiteral("Name[ar]="))) nameAr = line.mid(9);
                else if (line.startsWith(QStringLiteral("Exec=")) && execCmd.isEmpty()) execCmd = line.mid(5);
                else if (line.startsWith(QStringLiteral("Comment=")) && comment.isEmpty()) comment = line.mid(8);
                else if (line.startsWith(QStringLiteral("Categories="))) categories = line.mid(11);
                else if (line == QStringLiteral("NoDisplay=true")) noDisplay = true;
            }
            if (noDisplay || name.isEmpty() || execCmd.isEmpty()) continue;

            // Verify executable actually exists on disk so every launcher button is real
            QString cleanExec = execCmd;
            cleanExec.remove(QRegularExpression(QStringLiteral("%[fFuUdDnNickvm]")));
            cleanExec = cleanExec.trimmed();
            const QString binToken = cleanExec.split(QLatin1Char(' '), Qt::SkipEmptyParts).value(0);
            const bool exists = QFileInfo::exists(binToken) || !QStandardPaths::findExecutable(binToken).isEmpty();
            if (!exists) continue;

            const QString localizedName = (isRtl() && !nameAr.isEmpty()) ? nameAr : name;
            if (!q.isEmpty() && !localizedName.toLower().contains(q) && !name.toLower().contains(q) &&
                !comment.toLower().contains(q)) {
                continue;
            }
            seen.insert(fname);
            QVariantMap item;
            item[QStringLiteral("id")] = fname;
            item[QStringLiteral("name")] = localizedName;
            item[QStringLiteral("exec")] = cleanExec;
            item[QStringLiteral("comment")] = comment;
            item[QStringLiteral("categories")] = categories;
            apps.append(item);
        }
    }
    return apps;
}

QVariantList YohadosSystemBackend::listNetworkInterfaces() const {
    QVariantList list;
    QDir netDir(QStringLiteral("/sys/class/net"));
    for (const QString& iface : netDir.entryList(QDir::Dirs | QDir::NoDotAndDotDot)) {
        QVariantMap item;
        item[QStringLiteral("name")] = iface;
        item[QStringLiteral("state")] = readTrimmedFile(netDir.filePath(iface + QStringLiteral("/operstate")));
        item[QStringLiteral("mac")] = readTrimmedFile(netDir.filePath(iface + QStringLiteral("/address")));
        item[QStringLiteral("rxBytes")] =
            readTrimmedFile(netDir.filePath(iface + QStringLiteral("/statistics/rx_bytes"))).toLongLong();
        item[QStringLiteral("txBytes")] =
            readTrimmedFile(netDir.filePath(iface + QStringLiteral("/statistics/tx_bytes"))).toLongLong();
        list.append(item);
    }
    return list;
}

QVariantList YohadosSystemBackend::listStorageMounts() const {
    QVariantList list;
    for (const QStorageInfo& st : QStorageInfo::mountedVolumes()) {
        if (!st.isValid() || !st.isReady() || st.bytesTotal() <= 0) continue;
        QVariantMap m;
        m[QStringLiteral("rootPath")] = st.rootPath();
        m[QStringLiteral("device")] = QString::fromUtf8(st.device());
        m[QStringLiteral("fsType")] = QString::fromUtf8(st.fileSystemType());
        m[QStringLiteral("totalGiB")] = QString::number(double(st.bytesTotal()) / (1024.0 * 1024.0 * 1024.0), 'f', 2);
        m[QStringLiteral("freeGiB")] = QString::number(double(st.bytesAvailable()) / (1024.0 * 1024.0 * 1024.0), 'f', 2);
        list.append(m);
    }
    return list;
}

QVariantList YohadosSystemBackend::listProcesses(int maxCount) const {
    QVariantList procs;
    QDir procDir(QStringLiteral("/proc"));
    int count = 0;
    for (const QString& entry : procDir.entryList(QDir::Dirs | QDir::NoDotAndDotDot)) {
        bool isPid = false;
        const int pid = entry.toInt(&isPid);
        if (!isPid) continue;
        const QString comm = readTrimmedFile(procDir.filePath(entry + QStringLiteral("/comm")));
        if (comm.isEmpty()) continue;
        QVariantMap p;
        p[QStringLiteral("pid")] = pid;
        p[QStringLiteral("name")] = comm;
        procs.append(p);
        if (++count >= maxCount) break;
    }
    return procs;
}

QVariantList YohadosSystemBackend::listDirectory(const QString& dirPath) const {
    QVariantList items;
    QDir d(dirPath.isEmpty() ? QDir::homePath() : dirPath);
    for (const QFileInfo& fi : d.entryInfoList(QDir::NoDotAndDotDot | QDir::AllEntries, QDir::DirsFirst | QDir::Name)) {
        QVariantMap m;
        m[QStringLiteral("name")] = fi.fileName();
        m[QStringLiteral("path")] = fi.absoluteFilePath();
        m[QStringLiteral("isDir")] = fi.isDir();
        m[QStringLiteral("size")] = fi.size();
        items.append(m);
    }
    return items;
}

QString YohadosSystemBackend::readRecentLogs(int lines) const {
    QProcess proc;
    proc.start(QStringLiteral("journalctl"),
               {QStringLiteral("-n"), QString::number(lines), QStringLiteral("--no-pager")});
    if (proc.waitForFinished(2500) && proc.exitCode() == 0) {
        const QString out = QString::fromUtf8(proc.readAllStandardOutput()).trimmed();
        if (!out.isEmpty()) return out;
    }
    const QString dmesg = readTrimmedFile(QStringLiteral("/proc/version"));
    return dmesg.isEmpty() ? QStringLiteral("No systemd journal entries accessible for current user.") : dmesg;
}

QVariantMap YohadosSystemBackend::readSecurityStatus() const {
    QVariantMap sec;
    const QString lsm = readTrimmedFile(QStringLiteral("/sys/kernel/security/lsm"));
    sec[QStringLiteral("activeLsm")] = lsm.isEmpty() ? QStringLiteral("Not exposed in guest kernel") : lsm;
    sec[QStringLiteral("kptrRestrict")] = readTrimmedFile(QStringLiteral("/proc/sys/kernel/kptr_restrict"));
    sec[QStringLiteral("yamaPtrace")] = readTrimmedFile(QStringLiteral("/proc/sys/kernel/yama/ptrace_scope"));
    sec[QStringLiteral("nftablesConfigured")] = QFileInfo::exists(QStringLiteral("/etc/nftables.conf"));
    sec[QStringLiteral("runningAsNonRoot")] = (geteuid_safe() != 0);
    return sec;
}

bool YohadosSystemBackend::launchApplication(const QString& execCommand) {
    const QStringList args = QProcess::splitCommand(execCommand);
    if (args.isEmpty()) return false;
    return QProcess::startDetached(args.first(), args.mid(1));
}

QString YohadosSystemBackend::runSafeTerminalCommand(const QString& commandLine) const {
    if (commandLine.trimmed().isEmpty()) return QString();
    QProcess p;
    p.start(QStringLiteral("/bin/sh"), {QStringLiteral("-c"), commandLine});
    if (!p.waitForFinished(5000)) {
        p.kill();
        return QStringLiteral("Command timed out after 5s.");
    }
    return QString::fromUtf8(p.readAllStandardOutput() + p.readAllStandardError());
}

void YohadosSystemBackend::setYpmPaths(const QString& ypmBinary, const QString& ypmRoot) {
    m_ypmBinary = ypmBinary;
    m_ypmRoot = ypmRoot;
}

QVariantList YohadosSystemBackend::queryYpmPackages(const QString& searchQuery) {
    QProcess p;
    QStringList args = {QStringLiteral("--root"), m_ypmRoot, QStringLiteral("--json"), QStringLiteral("search")};
    if (!searchQuery.trimmed().isEmpty()) {
        args.append(searchQuery.trimmed());
    }
    p.start(m_ypmBinary, args);
    if (!p.waitForFinished(10000) || p.exitCode() != 0) {
        return {};
    }
    const auto doc = QJsonDocument::fromJson(p.readAllStandardOutput());
    return doc.isArray() ? doc.array().toVariantList() : QVariantList{};
}

QVariantMap YohadosSystemBackend::executeYpmAction(const QString& action, const QString& packageName, bool dryRun) {
    QVariantMap result;
    QStringList args = {QStringLiteral("--root"), m_ypmRoot, QStringLiteral("--json")};
    if (action == QStringLiteral("sync")) {
        args.append(QStringLiteral("sync"));
    } else if (action == QStringLiteral("install") || action == QStringLiteral("remove") ||
               action == QStringLiteral("upgrade")) {
        args.append(action);
        if (dryRun) args.append(QStringLiteral("--dry-run"));
        if (!packageName.trimmed().isEmpty()) args.append(packageName.trimmed());
    } else {
        result[QStringLiteral("ok")] = false;
        result[QStringLiteral("error")] = QStringLiteral("Unsupported action: ") + action;
        return result;
    }

    QProcess p;
    p.start(m_ypmBinary, args);
    if (!p.waitForFinished(30000)) {
        p.kill();
        result[QStringLiteral("ok")] = false;
        result[QStringLiteral("error")] = QStringLiteral("YPM process timed out");
        return result;
    }
    result[QStringLiteral("ok")] = (p.exitCode() == 0);
    result[QStringLiteral("stdout")] = QString::fromUtf8(p.readAllStandardOutput()).trimmed();
    result[QStringLiteral("error")] = QString::fromUtf8(p.readAllStandardError()).trimmed();
    return result;
}

QVariantMap YohadosSystemBackend::validateInstallerConfig(const QVariantMap& cfg) const {
    QVariantMap res;
    QStringList errors;

    const QString disk = cfg.value(QStringLiteral("targetDisk")).toString().trimmed();
    const bool isPhysicalHostDisk = cfg.value(QStringLiteral("isPhysicalHostDisk"), false).toBool();
    const bool explicitConfirm = cfg.value(QStringLiteral("explicitFormatConfirmed"), false).toBool();
    const QString fsType = cfg.value(QStringLiteral("filesystem")).toString();
    const QString username = cfg.value(QStringLiteral("username")).toString().trimmed();
    const QString password = cfg.value(QStringLiteral("password")).toString();

    if (disk.isEmpty()) {
        errors.append(QStringLiteral("No installation target disk selected."));
    }
    if (isPhysicalHostDisk) {
        errors.append(QStringLiteral("SAFETY BLOCK: Physical host disk formatting is blocked without explicit bare-metal override."));
    }
    if (!explicitConfirm) {
        errors.append(QStringLiteral("Explicit destructive disk formatting confirmation is required."));
    }
    if (fsType != QStringLiteral("btrfs") && fsType != QStringLiteral("ext4")) {
        errors.append(QStringLiteral("Filesystem must be 'btrfs' or 'ext4'."));
    }
    if (username.isEmpty() || username == QStringLiteral("root")) {
        errors.append(QStringLiteral("A non-root daily user account name is required."));
    }
    if (password.size() < 8) {
        errors.append(QStringLiteral("User password must be at least 8 characters."));
    }

    res[QStringLiteral("valid")] = errors.isEmpty();
    res[QStringLiteral("errors")] = errors;
    return res;
}
