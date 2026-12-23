import QtQuick 2.15
import QtQuick.Window 2.15

Window {
    id: root
    width: 1280
    height: 800
    visible: true
    title: "YOHADOS Desktop Environment (Wayland / Qt 6)"
    color: backend.highContrast ? "#000000" : "#0b1120"

    property bool launcherOpen: false
    property bool quickSettingsOpen: false
    property string searchQuery: ""
    property var appList: backend.scanDesktopApplications("")
    property var metrics: backend.readSystemMetrics()

    LayoutMirroring.enabled: backend.isRtl
    LayoutMirroring.childrenInherit: true

    Timer {
        interval: 2500
        running: true
        repeat: true
        onTriggered: root.metrics = backend.readSystemMetrics()
    }

    // Desktop Wallpaper Background Canvas
    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            GradientStop { position: 0.0; color: backend.highContrast ? "#000000" : "#0f172a" }
            GradientStop { position: 0.6; color: backend.highContrast ? "#000000" : "#1e293b" }
            GradientStop { position: 1.0; color: backend.highContrast ? "#111111" : "#0b132b" }
        }

        Column {
            anchors.centerIn: parent
            spacing: 10
            Text {
                text: "YOHADOS OS 1.0"
                color: backend.highContrast ? "#ffff00" : "#e2e8f0"
                font.pixelSize: Math.round(34 * backend.fontScale)
                font.bold: true
            }
            Text {
                text: "Workspace " + backend.activeWorkspace + "  |  Kernel: " + (root.metrics.kernel || "")
                color: backend.highContrast ? "#ffffff" : "#94a3b8"
                font.pixelSize: Math.round(14 * backend.fontScale)
            }
        }
    }

    // Top Panel / Taskbar
    Rectangle {
        id: topPanel
        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        height: Math.round(44 * backend.fontScale)
        color: backend.highContrast ? "#000000" : "#cc0f172a"
        border.color: backend.highContrast ? "#ffff00" : "#334155"
        border.width: 1

        Row {
            anchors.left: parent.left
            anchors.leftMargin: 12
            anchors.verticalCenter: parent.verticalCenter
            spacing: 10

            // Launcher Button
            Rectangle {
                width: Math.round(130 * backend.fontScale)
                height: Math.round(30 * backend.fontScale)
                radius: 6
                color: root.launcherOpen ? "#2563eb" : "#1e293b"
                border.color: backend.highContrast ? "#ffff00" : "#3b82f6"
                Text {
                    anchors.centerIn: parent
                    text: backend.trKey("desktop", "launcher")
                    color: "#ffffff"
                    font.pixelSize: Math.round(13 * backend.fontScale)
                }
                MouseArea {
                    anchors.fill: parent
                    onClicked: {
                        root.appList = backend.scanDesktopApplications(root.searchQuery)
                        root.launcherOpen = !root.launcherOpen
                    }
                }
            }

            // 4 Workspaces Switcher
            Repeater {
                model: [1, 2, 3, 4]
                Rectangle {
                    width: 28
                    height: 28
                    radius: 5
                    color: backend.activeWorkspace === modelData ? "#0284c7" : "#1e293b"
                    border.color: backend.highContrast ? "#ffffff" : "#475569"
                    Text {
                        anchors.centerIn: parent
                        text: modelData
                        color: "#ffffff"
                        font.pixelSize: Math.round(12 * backend.fontScale)
                    }
                    MouseArea {
                        anchors.fill: parent
                        onClicked: backend.activeWorkspace = modelData
                    }
                }
            }
        }

        // Right Status & Quick Settings Controls
        Row {
            anchors.right: parent.right
            anchors.rightMargin: 12
            anchors.verticalCenter: parent.verticalCenter
            spacing: 10

            Text {
                anchors.verticalCenter: parent.verticalCenter
                text: "RAM: " + (root.metrics.memUsedMiB || 0) + "/" + (root.metrics.memTotalMiB || 0) + " MiB"
                color: "#cbd5e1"
                font.pixelSize: Math.round(12 * backend.fontScale)
            }

            // Language EN / AR RTL Toggle
            Rectangle {
                width: Math.round(110 * backend.fontScale)
                height: Math.round(28 * backend.fontScale)
                radius: 5
                color: "#1e293b"
                border.color: "#475569"
                Text {
                    anchors.centerIn: parent
                    text: backend.trKey("desktop", "language_toggle")
                    color: "#f8fafc"
                    font.pixelSize: Math.round(12 * backend.fontScale)
                }
                MouseArea {
                    anchors.fill: parent
                    onClicked: backend.language = (backend.language === "en" ? "ar" : "en")
                }
            }

            // Quick Settings Toggle
            Rectangle {
                width: Math.round(130 * backend.fontScale)
                height: Math.round(28 * backend.fontScale)
                radius: 5
                color: root.quickSettingsOpen ? "#2563eb" : "#1e293b"
                border.color: "#475569"
                Text {
                    anchors.centerIn: parent
                    text: backend.trKey("desktop", "quick_settings")
                    color: "#f8fafc"
                    font.pixelSize: Math.round(12 * backend.fontScale)
                }
                MouseArea {
                    anchors.fill: parent
                    onClicked: root.quickSettingsOpen = !root.quickSettingsOpen
                }
            }

            // Lock Screen Button
            Rectangle {
                width: Math.round(105 * backend.fontScale)
                height: Math.round(28 * backend.fontScale)
                radius: 5
                color: "#7f1d1d"
                Text {
                    anchors.centerIn: parent
                    text: backend.trKey("desktop", "lock")
                    color: "#ffffff"
                    font.pixelSize: Math.round(12 * backend.fontScale)
                }
                MouseArea {
                    anchors.fill: parent
                    onClicked: backend.screenLocked = true
                }
            }
        }
    }

    // Application Launcher Drawer (points strictly to verified installed .desktop applications)
    Rectangle {
        visible: root.launcherOpen
        anchors.top: topPanel.bottom
        anchors.left: parent.left
        anchors.margins: 12
        width: 400
        height: 460
        radius: 10
        color: backend.highContrast ? "#000000" : "#f20f172a"
        border.color: backend.highContrast ? "#ffff00" : "#3b82f6"
        border.width: 1

        Column {
            anchors.fill: parent
            anchors.margins: 14
            spacing: 10

            Text {
                text: backend.trKey("desktop", "launcher") + " (" + root.appList.length + ")"
                color: "#ffffff"
                font.bold: true
                font.pixelSize: Math.round(16 * backend.fontScale)
            }

            ListView {
                width: parent.width
                height: parent.height - 50
                clip: true
                model: root.appList
                spacing: 6
                delegate: Rectangle {
                    width: ListView.view.width
                    height: 44
                    radius: 6
                    color: "#1e293b"
                    border.color: "#334155"
                    Text {
                        anchors.verticalCenter: parent.verticalCenter
                        anchors.left: parent.left
                        anchors.leftMargin: 12
                        text: modelData.name + "  (" + modelData.exec + ")"
                        color: "#f8fafc"
                        font.pixelSize: Math.round(13 * backend.fontScale)
                    }
                    MouseArea {
                        anchors.fill: parent
                        onClicked: {
                            backend.launchApplication(modelData.exec)
                            root.launcherOpen = false
                        }
                    }
                }
            }
        }
    }

    // Quick Settings & Accessibility Drawer
    Rectangle {
        visible: root.quickSettingsOpen
        anchors.top: topPanel.bottom
        anchors.right: parent.right
        anchors.margins: 12
        width: 340
        height: 280
        radius: 10
        color: backend.highContrast ? "#000000" : "#f20f172a"
        border.color: backend.highContrast ? "#ffff00" : "#475569"

        Column {
            anchors.fill: parent
            anchors.margins: 14
            spacing: 12

            Text {
                text: backend.trKey("desktop", "quick_settings")
                color: "#ffffff"
                font.bold: true
                font.pixelSize: Math.round(15 * backend.fontScale)
            }
            Text {
                text: "Thermal: " + (root.metrics.temperature || "Unavailable")
                color: "#cbd5e1"
                font.pixelSize: Math.round(12 * backend.fontScale)
            }
            Text {
                text: "DRM GPU: " + (root.metrics.drmDevices || "None")
                color: "#cbd5e1"
                font.pixelSize: Math.round(12 * backend.fontScale)
            }

            // High Contrast Accessibility Toggle
            Rectangle {
                width: parent.width
                height: 34
                radius: 6
                color: backend.highContrast ? "#ca8a04" : "#1e293b"
                Text {
                    anchors.centerIn: parent
                    text: backend.trKey("desktop", "high_contrast") + ": " + (backend.highContrast ? "ON" : "OFF")
                    color: "#ffffff"
                    font.pixelSize: Math.round(13 * backend.fontScale)
                }
                MouseArea {
                    anchors.fill: parent
                    onClicked: backend.highContrast = !backend.highContrast
                }
            }

            // Text Scale Accessibility Controls
            Row {
                spacing: 8
                Rectangle {
                    width: 90; height: 32; radius: 5; color: "#1e293b"
                    Text { anchors.centerIn: parent; text: "A- (0.9x)"; color: "#ffffff" }
                    MouseArea { anchors.fill: parent; onClicked: backend.fontScale = 0.9 }
                }
                Rectangle {
                    width: 90; height: 32; radius: 5; color: "#1e293b"
                    Text { anchors.centerIn: parent; text: "A (1.0x)"; color: "#ffffff" }
                    MouseArea { anchors.fill: parent; onClicked: backend.fontScale = 1.0 }
                }
                Rectangle {
                    width: 90; height: 32; radius: 5; color: "#1e293b"
                    Text { anchors.centerIn: parent; text: "A+ (1.25x)"; color: "#ffffff" }
                    MouseArea { anchors.fill: parent; onClicked: backend.fontScale = 1.25 }
                }
            }
        }
    }

    // Session Lock Screen Overlay
    Rectangle {
        visible: backend.screenLocked
        anchors.fill: parent
        color: "#f5020617"
        z: 100

        Column {
            anchors.centerIn: parent
            spacing: 16
            Text {
                text: "YOHADOS Session Locked"
                color: "#f8fafc"
                font.pixelSize: 28
                font.bold: true
            }
            Rectangle {
                width: 180
                height: 40
                radius: 8
                color: "#2563eb"
                Text {
                    anchors.centerIn: parent
                    text: "Unlock Session"
                    color: "#ffffff"
                    font.pixelSize: 15
                }
                MouseArea {
                    anchors.fill: parent
                    onClicked: backend.screenLocked = false
                }
            }
        }
    }
}
