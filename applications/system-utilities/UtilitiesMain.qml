import QtQuick 2.15
import QtQuick.Window 2.15

Window {
    id: utilWin
    width: 1120
    height: 740
    visible: true
    title: "YOHADOS System Utilities Suite (" + activeTab + ")"
    color: "#0f172a"

    LayoutMirroring.enabled: backend.isRtl
    LayoutMirroring.childrenInherit: true

    property string activeTab: initialModule || "monitor"
    property var metrics: backend.readSystemMetrics()
    property var netIfaces: backend.listNetworkInterfaces()
    property var mounts: backend.listStorageMounts()
    property var procs: backend.listProcesses(35)
    property var files: backend.listDirectory("/")
    property var secStatus: backend.readSecurityStatus()
    property string logDump: backend.readRecentLogs(40)
    property string termOutput: "YOHADOS Terminal Ready.\n"

    readonly property var modules: [
        { id: "monitor", label: "System Monitor" },
        { id: "settings", label: "Settings" },
        { id: "terminal", label: "Terminal" },
        { id: "files", label: "File Manager" },
        { id: "network", label: "Network Manager" },
        { id: "storage", label: "Storage Manager" },
        { id: "updates", label: "Update Manager" },
        { id: "backup", label: "Backup Manager" },
        { id: "security", label: "Security Center" },
        { id: "logs", label: "Log Viewer" },
        { id: "processes", label: "Process Manager" },
        { id: "display", label: "Display Manager" },
        { id: "power", label: "Power Manager" }
    ]

    Row {
        anchors.fill: parent

        // Left Sidebar listing all 13 mandatory Section 14 utilities
        Rectangle {
            width: 220
            height: parent.height
            color: "#020617"
            border.color: "#1e293b"

            ListView {
                anchors.fill: parent
                anchors.margins: 8
                spacing: 4
                model: utilWin.modules
                delegate: Rectangle {
                    width: ListView.view.width
                    height: 38
                    radius: 6
                    color: utilWin.activeTab === modelData.id ? "#2563eb" : "#0f172a"
                    Text {
                        anchors.verticalCenter: parent.verticalCenter
                        anchors.left: parent.left
                        anchors.leftMargin: 12
                        text: modelData.label
                        color: "#f8fafc"
                        font.pixelSize: 13
                    }
                    MouseArea {
                        anchors.fill: parent
                        onClicked: {
                            utilWin.activeTab = modelData.id
                            utilWin.metrics = backend.readSystemMetrics()
                        }
                    }
                }
            }
        }

        // Main Inspection Pane reading live Linux /proc, /sys, statvfs, journal, & YPM
        Rectangle {
            width: parent.width - 220
            height: parent.height
            color: "#0f172a"

            Column {
                anchors.fill: parent
                anchors.margins: 20
                spacing: 12

                Text {
                    text: "YOHADOS " + utilWin.activeTab.toUpperCase()
                    color: "#38bdf8"
                    font.pixelSize: 22
                    font.bold: true
                }

                // System Monitor / Display / Power metrics
                Column {
                    visible: utilWin.activeTab === "monitor" || utilWin.activeTab === "display" || utilWin.activeTab === "power" || utilWin.activeTab === "settings"
                    spacing: 8
                    Text { text: "CPU Model: " + (utilWin.metrics.cpuModel || ""); color: "#f8fafc"; font.pixelSize: 14 }
                    Text { text: "CPU Utilization (/proc/stat): " + (utilWin.metrics.cpuPercent || 0) + " %"; color: "#f8fafc"; font.pixelSize: 14 }
                    Text { text: "Memory (/proc/meminfo): " + (utilWin.metrics.memUsedMiB || 0) + " / " + (utilWin.metrics.memTotalMiB || 0) + " MiB"; color: "#f8fafc"; font.pixelSize: 14 }
                    Text { text: "Swap: " + (utilWin.metrics.swapUsedMiB || 0) + " / " + (utilWin.metrics.swapTotalMiB || 0) + " MiB"; color: "#f8fafc"; font.pixelSize: 14 }
                    Text { text: "Thermal (/sys/class/hwmon): " + (utilWin.metrics.temperature || "Unavailable"); color: "#fbbf24"; font.pixelSize: 14 }
                    Text { text: "DRM / GPU (/sys/class/drm): " + (utilWin.metrics.drmDevices || "None"); color: "#cbd5e1"; font.pixelSize: 14 }
                    Text { text: "Hardware Backlight Control: " + (utilWin.metrics.brightnessSupported ? "Supported" : "Not present on this display"); color: "#cbd5e1"; font.pixelSize: 14 }
                }

                // Network Manager
                ListView {
                    visible: utilWin.activeTab === "network"
                    width: parent.width; height: 420; spacing: 6
                    model: utilWin.netIfaces
                    delegate: Rectangle {
                        width: ListView.view.width; height: 44; radius: 6; color: "#1e293b"
                        Text {
                            anchors.verticalCenter: parent.verticalCenter; anchors.left: parent.left; anchors.leftMargin: 12
                            text: modelData.name + " [" + modelData.state + "]  MAC: " + modelData.mac + "  RX: " + modelData.rxBytes + " B  TX: " + modelData.txBytes + " B"
                            color: "#f8fafc"
                        }
                    }
                }

                // Storage & Backup Manager
                ListView {
                    visible: utilWin.activeTab === "storage" || utilWin.activeTab === "backup"
                    width: parent.width; height: 420; spacing: 6
                    model: utilWin.mounts
                    delegate: Rectangle {
                        width: ListView.view.width; height: 44; radius: 6; color: "#1e293b"
                        Text {
                            anchors.verticalCenter: parent.verticalCenter; anchors.left: parent.left; anchors.leftMargin: 12
                            text: modelData.rootPath + " (" + modelData.fsType + " on " + modelData.device + ") — Free: " + modelData.freeGiB + " / " + modelData.totalGiB + " GiB"
                            color: "#f8fafc"
                        }
                    }
                }

                // Process Manager
                ListView {
                    visible: utilWin.activeTab === "processes"
                    width: parent.width; height: 480; spacing: 4; clip: true
                    model: utilWin.procs
                    delegate: Rectangle {
                        width: ListView.view.width; height: 30; radius: 4; color: "#1e293b"
                        Text {
                            anchors.verticalCenter: parent.verticalCenter; anchors.left: parent.left; anchors.leftMargin: 10
                            text: "PID " + modelData.pid + "  —  " + modelData.name
                            color: "#e2e8f0"
                        }
                    }
                }

                // File Manager
                ListView {
                    visible: utilWin.activeTab === "files"
                    width: parent.width; height: 480; spacing: 4; clip: true
                    model: utilWin.files
                    delegate: Rectangle {
                        width: ListView.view.width; height: 32; radius: 4; color: "#1e293b"
                        Text {
                            anchors.verticalCenter: parent.verticalCenter; anchors.left: parent.left; anchors.leftMargin: 10
                            text: (modelData.isDir ? "[DIR] " : "[FILE] ") + modelData.name + " (" + modelData.size + " B)"
                            color: modelData.isDir ? "#38bdf8" : "#e2e8f0"
                        }
                        MouseArea {
                            anchors.fill: parent
                            onClicked: if (modelData.isDir) utilWin.files = backend.listDirectory(modelData.path)
                        }
                    }
                }

                // Security Center
                Column {
                    visible: utilWin.activeTab === "security"
                    spacing: 8
                    Text { text: "Active Kernel LSMs: " + (utilWin.secStatus.activeLsm || ""); color: "#f8fafc" }
                    Text { text: "kernel.kptr_restrict: " + (utilWin.secStatus.kptrRestrict || ""); color: "#f8fafc" }
                    Text { text: "kernel.yama.ptrace_scope: " + (utilWin.secStatus.yamaPtrace || ""); color: "#f8fafc" }
                    Text { text: "nftables Policy Present: " + (utilWin.secStatus.nftablesConfigured ? "YES" : "NO"); color: "#4ade80" }
                    Text { text: "Non-Root Session: " + (utilWin.secStatus.runningAsNonRoot ? "YES (Least Privilege)" : "ROOT SESSION"); color: "#fbbf24" }
                }

                // Log Viewer & Terminal & Update Manager
                Rectangle {
                    visible: utilWin.activeTab === "logs" || utilWin.activeTab === "terminal" || utilWin.activeTab === "updates"
                    width: parent.width
                    height: 460
                    radius: 8
                    color: "#020617"
                    border.color: "#334155"
                    Text {
                        anchors.fill: parent
                        anchors.margins: 12
                        text: utilWin.activeTab === "logs" ? utilWin.logDump : utilWin.termOutput
                        color: "#a7f3d0"
                        font.family: "monospace"
                        font.pixelSize: 12
                        wrapMode: Text.WrapAnywhere
                    }
                }
            }
        }
    }
}
