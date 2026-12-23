#pragma once

#include <QDir>
#include <QFile>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QObject>
#include <QProcess>
#include <QString>
#include <QVariantList>
#include <QVariantMap>

class YohadosSystemBackend : public QObject {
    Q_OBJECT
    Q_PROPERTY(QString language READ language WRITE setLanguage NOTIFY settingsChanged)
    Q_PROPERTY(bool isRtl READ isRtl NOTIFY settingsChanged)
    Q_PROPERTY(QString theme READ theme WRITE setTheme NOTIFY settingsChanged)
    Q_PROPERTY(bool highContrast READ highContrast WRITE setHighContrast NOTIFY settingsChanged)
    Q_PROPERTY(double fontScale READ fontScale WRITE setFontScale NOTIFY settingsChanged)
    Q_PROPERTY(QString wallpaper READ wallpaper WRITE setWallpaper NOTIFY settingsChanged)
    Q_PROPERTY(int activeWorkspace READ activeWorkspace WRITE setActiveWorkspace NOTIFY workspaceChanged)
    Q_PROPERTY(bool screenLocked READ screenLocked WRITE setScreenLocked NOTIFY lockChanged)

public:
    explicit YohadosSystemBackend(const QString& configPath = QString(), QObject* parent = nullptr);

    QString language() const { return m_language; }
    void setLanguage(const QString& lang);
    bool isRtl() const { return m_language == QStringLiteral("ar"); }

    QString theme() const { return m_theme; }
    void setTheme(const QString& t);

    bool highContrast() const { return m_highContrast; }
    void setHighContrast(bool hc);

    double fontScale() const { return m_fontScale; }
    void setFontScale(double scale);

    QString wallpaper() const { return m_wallpaper; }
    void setWallpaper(const QString& wp);

    int activeWorkspace() const { return m_activeWorkspace; }
    void setActiveWorkspace(int ws);

    bool screenLocked() const { return m_screenLocked; }
    void setScreenLocked(bool locked);

    Q_INVOKABLE QString trKey(const QString& section, const QString& key) const;

    // Real OS Metrics & System Utilities APIs (never fabricates missing sensors)
    Q_INVOKABLE QVariantMap readSystemMetrics();
    Q_INVOKABLE QVariantList scanDesktopApplications(const QString& filter = QString()) const;
    Q_INVOKABLE QVariantList listNetworkInterfaces() const;
    Q_INVOKABLE QVariantList listStorageMounts() const;
    Q_INVOKABLE QVariantList listProcesses(int maxCount = 40) const;
    Q_INVOKABLE QVariantList listDirectory(const QString& dirPath) const;
    Q_INVOKABLE QString readRecentLogs(int lines = 60) const;
    Q_INVOKABLE QVariantMap readSecurityStatus() const;
    Q_INVOKABLE bool launchApplication(const QString& execCommand);
    Q_INVOKABLE QString runSafeTerminalCommand(const QString& commandLine) const;

    // Real YPM Software Center Integration
    Q_INVOKABLE void setYpmPaths(const QString& ypmBinary, const QString& ypmRoot);
    Q_INVOKABLE QVariantList queryYpmPackages(const QString& searchQuery = QString());
    Q_INVOKABLE QVariantMap executeYpmAction(const QString& action, const QString& packageName, bool dryRun = false);

    // 18-Step Graphical Installer Safety & Validation Engine
    Q_INVOKABLE QVariantMap validateInstallerConfig(const QVariantMap& cfg) const;

    void loadSettings();
    void saveSettings() const;

signals:
    void settingsChanged();
    void workspaceChanged();
    void lockChanged();
    void notificationPosted(const QString& title, const QString& body);

private:
    QString m_configPath;
    QString m_language = QStringLiteral("en");
    QString m_theme = QStringLiteral("yohados-dark");
    bool m_highContrast = false;
    double m_fontScale = 1.0;
    QString m_wallpaper = QStringLiteral("/usr/share/yohados/wallpapers/aurora.svg");
    int m_activeWorkspace = 1;
    bool m_screenLocked = false;

    quint64 m_prevCpuIdle = 0;
    quint64 m_prevCpuTotal = 0;

    QString m_ypmBinary = QStringLiteral("/usr/bin/ypm");
    QString m_ypmRoot = QStringLiteral("/");
};
