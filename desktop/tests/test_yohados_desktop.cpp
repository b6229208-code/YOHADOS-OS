#include "YohadosSystemBackend.hpp"

#include <QTemporaryDir>
#include <QtTest>

class TestYohadosDesktop : public QObject {
    Q_OBJECT

private slots:
    void testRealSystemMetricsAndHonestSensors() {
        QTemporaryDir tmp;
        YohadosSystemBackend backend(tmp.filePath(QStringLiteral("settings.json")));
        const QVariantMap m = backend.readSystemMetrics();
        QVERIFY(!m.value(QStringLiteral("kernel")).toString().isEmpty());
        QVERIFY(m.value(QStringLiteral("memTotalMiB")).toLongLong() > 0);
        // Temperature must either be a real °C value from /sys/class/hwmon or honest "Unavailable..."
        const QString temp = m.value(QStringLiteral("temperature")).toString();
        QVERIFY(temp.contains(QStringLiteral("°C")) || temp.startsWith(QStringLiteral("Unavailable")));
    }

    void testSettingsPersistenceAndArabicRtlLocalization() {
        QTemporaryDir tmp;
        const QString cfgPath = tmp.filePath(QStringLiteral("settings.json"));
        {
            YohadosSystemBackend b1(cfgPath);
            QCOMPARE(b1.language(), QStringLiteral("en"));
            QVERIFY(!b1.isRtl());

            b1.setLanguage(QStringLiteral("ar"));
            b1.setHighContrast(true);
            b1.setFontScale(1.25);
            QVERIFY(b1.isRtl());
            QVERIFY(b1.trKey(QStringLiteral("desktop"), QStringLiteral("launcher")).contains(QString::fromUtf8("التطبيقات")));
        }
        {
            // Reload from disk and verify every setting persisted
            YohadosSystemBackend b2(cfgPath);
            QCOMPARE(b2.language(), QStringLiteral("ar"));
            QVERIFY(b2.isRtl());
            QVERIFY(b2.highContrast());
            QCOMPARE(b2.fontScale(), 1.25);
        }
    }

    void testNetworkStorageProcessAndSecurityInspection() {
        QTemporaryDir tmp;
        YohadosSystemBackend backend(tmp.filePath(QStringLiteral("settings.json")));
        QVERIFY(!backend.listNetworkInterfaces().isEmpty());
        QVERIFY(!backend.listStorageMounts().isEmpty());
        QVERIFY(!backend.listProcesses(10).isEmpty());
        const QVariantMap sec = backend.readSecurityStatus();
        QVERIFY(sec.contains(QStringLiteral("activeLsm")));
    }

    void testInstallerPhysicalDiskSafetyGuard() {
        QTemporaryDir tmp;
        YohadosSystemBackend backend(tmp.filePath(QStringLiteral("settings.json")));

        // Physical host disk MUST be blocked
        QVariantMap badCfg;
        badCfg[QStringLiteral("targetDisk")] = QStringLiteral("/dev/nvme0n1");
        badCfg[QStringLiteral("isPhysicalHostDisk")] = true;
        badCfg[QStringLiteral("explicitFormatConfirmed")] = true;
        badCfg[QStringLiteral("filesystem")] = QStringLiteral("btrfs");
        badCfg[QStringLiteral("username")] = QStringLiteral("yohados");
        badCfg[QStringLiteral("password")] = QStringLiteral("StrongPass123!");
        const QVariantMap resBad = backend.validateInstallerConfig(badCfg);
        QVERIFY(!resBad.value(QStringLiteral("valid")).toBool());

        // Disposable virtual disk WITH explicit confirmation succeeds
        QVariantMap goodCfg = badCfg;
        goodCfg[QStringLiteral("targetDisk")] = QStringLiteral("/opt/yohados-build/vm-disks/test.img");
        goodCfg[QStringLiteral("isPhysicalHostDisk")] = false;
        const QVariantMap resGood = backend.validateInstallerConfig(goodCfg);
        QVERIFY(resGood.value(QStringLiteral("valid")).toBool());
    }
};

QTEST_MAIN(TestYohadosDesktop)
#include "test_yohados_desktop.moc"
