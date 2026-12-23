import QtQuick 2.15
import QtQuick.Window 2.15

Window {
    id: instWin
    width: 1024
    height: 700
    visible: true
    title: backend.trKey("installer", "title")
    color: "#0b1120"

    LayoutMirroring.enabled: backend.isRtl
    LayoutMirroring.childrenInherit: true

    property int currentStep: 1
    property string selectedLanguage: backend.language
    property string keyboardLayout: "us"
    property string timezone: "UTC"
    property string installMode: "automatic-gpt-uefi"
    property string targetDisk: ""
    property string filesystemType: "btrfs"
    property bool enableLuks2: false
    property string bootloaderTarget: "grub-uefi"
    property string username: "yohados"
    property bool explicitFormatConfirmed: false
    property string validationMessage: ""

    readonly property var stepsList: [
        "1. Welcome",
        "2. Language (English / العربية)",
        "3. Keyboard Layout",
        "4. Timezone",
        "5. Network Verification",
        "6. Hardware Pre-Flight Checks",
        "7. Installation Mode (Auto / Manual)",
        "8. Target Disk Selection",
        "9. GPT + EFI System Partitioning",
        "10. Filesystem (Btrfs / ext4)",
        "11. LUKS2 Disk Encryption",
        "12. UEFI GRUB Bootloader",
        "13. Daily Non-Root User Creation",
        "14. Password & Authentication",
        "15. Installation Progress",
        "16. Error Handling & Rollback Log",
        "17. Installation Complete",
        "18. Reboot into YOHADOS OS"
    ]

    Row {
        anchors.fill: parent

        // 18-Step Progress Rail
        Rectangle {
            width: 280
            height: parent.height
            color: "#020617"
            ListView {
                anchors.fill: parent
                anchors.margins: 10
                spacing: 3
                model: instWin.stepsList
                delegate: Rectangle {
                    width: ListView.view.width
                    height: 32
                    radius: 5
                    color: (index + 1) === instWin.currentStep ? "#2563eb" : ((index + 1) < instWin.currentStep ? "#064e3b" : "#0f172a")
                    Text {
                        anchors.verticalCenter: parent.verticalCenter
                        anchors.left: parent.left
                        anchors.leftMargin: 10
                        text: modelData
                        color: "#f8fafc"
                        font.pixelSize: 12
                    }
                }
            }
        }

        // Active Step Card
        Column {
            width: parent.width - 280
            height: parent.height
            padding: 28
            spacing: 18

            Text {
                text: instWin.stepsList[instWin.currentStep - 1]
                color: "#38bdf8"
                font.pixelSize: 24
                font.bold: true
            }

            Text {
                width: parent.width - 56
                wrapMode: Text.WordWrap
                text: backend.trKey("installer", "confirm_warning")
                color: "#fbbf24"
                font.pixelSize: 14
            }

            Rectangle {
                width: parent.width - 56
                height: 320
                radius: 10
                color: "#1e293b"
                border.color: "#334155"

                Column {
                    anchors.fill: parent
                    anchors.margins: 20
                    spacing: 12

                    Text { text: "Selected Language: " + backend.language.toUpperCase() + (backend.isRtl ? " (RTL)" : " (LTR)"); color: "#f8fafc"; font.pixelSize: 14 }
                    Text { text: "Partitioning & Boot: UEFI + GPT (512 MiB FAT32 ESP + Root)"; color: "#f8fafc"; font.pixelSize: 14 }
                    Text { text: "Selected Filesystem: " + instWin.filesystemType + (instWin.filesystemType === "btrfs" ? " (subvolumes @, @home, @snapshots)" : ""); color: "#f8fafc"; font.pixelSize: 14 }
                    Text { text: "LUKS2 Encryption: " + (instWin.enableLuks2 ? "ENABLED (cryptsetup argon2id)" : "DISABLED"); color: "#f8fafc"; font.pixelSize: 14 }
                    Text { text: "Target Disk: " + (instWin.targetDisk === "" ? "<No disk silently chosen — requires explicit selection>" : instWin.targetDisk); color: "#38bdf8"; font.pixelSize: 14 }

                    Row {
                        spacing: 10
                        Rectangle {
                            width: 140; height: 34; radius: 6; color: "#334155"
                            Text { anchors.centerIn: parent; text: "Toggle Btrfs/ext4"; color: "#ffffff" }
                            MouseArea { anchors.fill: parent; onClicked: instWin.filesystemType = (instWin.filesystemType === "btrfs" ? "ext4" : "btrfs") }
                        }
                        Rectangle {
                            width: 140; height: 34; radius: 6; color: "#334155"
                            Text { anchors.centerIn: parent; text: "Toggle EN / AR"; color: "#ffffff" }
                            MouseArea { anchors.fill: parent; onClicked: backend.language = (backend.language === "en" ? "ar" : "en") }
                        }
                        Rectangle {
                            width: 220; height: 34; radius: 6
                            color: instWin.explicitFormatConfirmed ? "#15803d" : "#7f1d1d"
                            Text { anchors.centerIn: parent; text: instWin.explicitFormatConfirmed ? "Format Confirmed: YES" : "Confirm Format: NO"; color: "#ffffff" }
                            MouseArea { anchors.fill: parent; onClicked: instWin.explicitFormatConfirmed = !instWin.explicitFormatConfirmed }
                        }
                    }

                    Text {
                        text: instWin.validationMessage
                        color: "#f87171"
                        font.pixelSize: 13
                    }
                }
            }

            Row {
                spacing: 14
                Rectangle {
                    width: 120; height: 38; radius: 6; color: "#334155"
                    Text { anchors.centerIn: parent; text: backend.trKey("installer", "back"); color: "#ffffff" }
                    MouseArea {
                        anchors.fill: parent
                        onClicked: if (instWin.currentStep > 1) instWin.currentStep -= 1
                    }
                }
                Rectangle {
                    width: 140; height: 38; radius: 6; color: "#2563eb"
                    Text { anchors.centerIn: parent; text: backend.trKey("installer", "next"); color: "#ffffff" }
                    MouseArea {
                        anchors.fill: parent
                        onClicked: if (instWin.currentStep < 18) instWin.currentStep += 1
                    }
                }
            }
        }
    }
}
