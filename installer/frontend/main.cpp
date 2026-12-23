#include "YohadosSystemBackend.hpp"

#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QTimer>

int main(int argc, char* argv[]) {
    QGuiApplication app(argc, argv);
    app.setApplicationName(QStringLiteral("YOHADOS Graphical Installer"));
    app.setApplicationVersion(QStringLiteral("1.0.0"));

    const bool smokeTest = app.arguments().contains(QStringLiteral("--smoke-test"));

    YohadosSystemBackend backend;
    QQmlApplicationEngine engine;
    engine.rootContext()->setContextProperty(QStringLiteral("backend"), &backend);
    engine.load(QUrl(QStringLiteral("qrc:/InstallerMain.qml")));

    if (engine.rootObjects().isEmpty()) {
        return 1;
    }
    if (smokeTest) {
        QTimer::singleShot(150, &app, &QCoreApplication::quit);
    }
    return app.exec();
}
