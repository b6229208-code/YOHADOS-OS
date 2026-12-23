import QtQuick 2.15
import QtQuick.Window 2.15

Window {
    id: scRoot
    width: 1080
    height: 720
    visible: true
    title: backend.trKey("software_center", "title")
    color: "#0f172a"

    LayoutMirroring.enabled: backend.isRtl
    LayoutMirroring.childrenInherit: true

    property var packages: backend.queryYpmPackages("")
    property string statusBanner: "Ready — Connected to signed YPM package database"

    Column {
        anchors.fill: parent
        anchors.margins: 16
        spacing: 12

        Row {
            spacing: 12
            Text {
                text: backend.trKey("software_center", "title")
                color: "#f8fafc"
                font.pixelSize: 22
                font.bold: true
            }
            Rectangle {
                width: 210; height: 34; radius: 6; color: "#2563eb"
                Text { anchors.centerIn: parent; text: backend.trKey("software_center", "sync"); color: "#ffffff" }
                MouseArea {
                    anchors.fill: parent
                    onClicked: {
                        var res = backend.executeYpmAction("sync", "", false)
                        scRoot.statusBanner = res.ok ? "Repositories verified & synced." : ("Repository Error: " + res.error)
                        scRoot.packages = backend.queryYpmPackages("")
                    }
                }
            }
            Rectangle {
                width: 150; height: 34; radius: 6; color: "#059669"
                Text { anchors.centerIn: parent; text: backend.trKey("software_center", "upgrade_all"); color: "#ffffff" }
                MouseArea {
                    anchors.fill: parent
                    onClicked: {
                        var res = backend.executeYpmAction("upgrade", "", false)
                        scRoot.statusBanner = res.ok ? "Upgrade complete." : ("Upgrade Error: " + res.error)
                        scRoot.packages = backend.queryYpmPackages("")
                    }
                }
            }
        }

        Rectangle {
            width: parent.width
            height: 32
            radius: 6
            color: "#1e293b"
            Text {
                anchors.verticalCenter: parent.verticalCenter
                anchors.left: parent.left
                anchors.leftMargin: 10
                text: scRoot.statusBanner
                color: "#38bdf8"
                font.pixelSize: 13
            }
        }

        ListView {
            width: parent.width
            height: parent.height - 100
            clip: true
            spacing: 8
            model: scRoot.packages
            delegate: Rectangle {
                width: ListView.view.width
                height: modelData.category === "cybersecurity-defensive" ? 116 : 86
                radius: 8
                color: "#1e293b"
                border.color: "#334155"

                Column {
                    anchors.left: parent.left
                    anchors.right: actionBtn.left
                    anchors.margins: 12
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: 4

                    Text {
                        text: modelData.name + "  v" + modelData.version + "  [" + modelData.channel + " | " + modelData.category + "]"
                        color: "#f8fafc"
                        font.bold: true
                        font.pixelSize: 14
                    }
                    Text {
                        text: modelData.summary + "  |  Size: " + modelData.download_size + " B  |  Key: " + modelData.signature_key_id
                        color: "#94a3b8"
                        font.pixelSize: 12
                        elide: Text.ElideRight
                    }
                    Text {
                        visible: modelData.category === "cybersecurity-defensive"
                        text: backend.trKey("software_center", "sec_warning")
                        color: "#fbbf24"
                        font.pixelSize: 11
                    }
                }

                Rectangle {
                    id: actionBtn
                    anchors.right: parent.right
                    anchors.rightMargin: 14
                    anchors.verticalCenter: parent.verticalCenter
                    width: 110
                    height: 34
                    radius: 6
                    color: modelData.installed ? "#b91c1c" : "#2563eb"
                    Text {
                        anchors.centerIn: parent
                        text: modelData.installed ? backend.trKey("software_center", "remove") : backend.trKey("software_center", "install")
                        color: "#ffffff"
                    }
                    MouseArea {
                        anchors.fill: parent
                        onClicked: {
                            var act = modelData.installed ? "remove" : "install"
                            var res = backend.executeYpmAction(act, modelData.name, false)
                            scRoot.statusBanner = res.ok ? (act + " " + modelData.name + " succeeded.") : ("YPM failure: " + res.error)
                            scRoot.packages = backend.queryYpmPackages("")
                        }
                    }
                }
            }
        }
    }
}
