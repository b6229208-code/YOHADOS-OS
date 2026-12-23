#include "YohadosSystemBackend.hpp"

#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QTimer>

int main(int argc, char* argv[]) {
    QGuiApplication app(argc, argv);
    app.setApplicationName(QStringLiteral("YOHADOS Software Center"));
    app.setApplicationVersion(QStringLiteral("1.0.0"));

    const QStringList args = app.arguments();
    const bool smokeTest = args.contains(QStringLiteral("--smoke-test"));

    YohadosSystemBackend backend;
    const int ypmBinIdx = args.indexOf(QStringLiteral("--ypm-bin"));
    const int ypmRootIdx = args.indexOf(QStringLiteral("--ypm-root"));
    if (ypmBinIdx > 0 && ypmBinIdx + 1 < args.size()) {
        const QString root = (ypmRootIdx > 0 && ypmRootIdx + 1 < args.size())
                                 ? args[ypmRootIdx + 1]
                                 : QStringLiteral("/");
        backend.setYpmPaths(args[ypmBinIdx + 1], root);
    }

    QQmlApplicationEngine engine;
    engine.rootContext()->setContextProperty(QStringLiteral("backend"), &backend);
    engine.load(QUrl(QStringLiteral("qrc:/SoftwareCenterMain.qml")));

    if (engine.rootObjects().isEmpty()) {
        return 1;
    }
    if (smokeTest) {
        QTimer::singleShot(150, &app, &QCoreApplication::quit);
    }
    return app.exec();
}
