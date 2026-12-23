#include "YohadosSystemBackend.hpp"

#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QTimer>

int main(int argc, char* argv[]) {
    QGuiApplication app(argc, argv);
    app.setApplicationName(QStringLiteral("YOHADOS System Utilities"));
    app.setApplicationVersion(QStringLiteral("1.0.0"));

    const QStringList args = app.arguments();
    const bool smokeTest = args.contains(QStringLiteral("--smoke-test"));
    QString initialModule = QStringLiteral("monitor");
    const int modIdx = args.indexOf(QStringLiteral("--module"));
    if (modIdx > 0 && modIdx + 1 < args.size()) {
        initialModule = args[modIdx + 1];
    }

    YohadosSystemBackend backend;
    QQmlApplicationEngine engine;
    engine.rootContext()->setContextProperty(QStringLiteral("backend"), &backend);
    engine.rootContext()->setContextProperty(QStringLiteral("initialModule"), initialModule);
    engine.load(QUrl(QStringLiteral("qrc:/UtilitiesMain.qml")));

    if (engine.rootObjects().isEmpty()) {
        return 1;
    }
    if (smokeTest) {
        QTimer::singleShot(150, &app, &QCoreApplication::quit);
    }
    return app.exec();
}
