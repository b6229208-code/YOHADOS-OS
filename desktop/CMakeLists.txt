cmake_minimum_required(VERSION 3.24)
project(YohadosDesktopSuite VERSION 1.0.0 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_AUTOMOC ON)
set(CMAKE_AUTORCC ON)
set(CMAKE_RUNTIME_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/bin")

find_package(Qt6 REQUIRED COMPONENTS Core Gui Qml Quick Test)

add_library(yohados_common STATIC
    common/YohadosSystemBackend.hpp
    common/YohadosSystemBackend.cpp
)
target_include_directories(yohados_common PUBLIC "${CMAKE_CURRENT_SOURCE_DIR}/common")
target_link_libraries(yohados_common PUBLIC Qt6::Core Qt6::Gui Qt6::Qml Qt6::Quick)

add_executable(yohados-shell
    shell/main.cpp
    shell/shell_resources.qrc
)
target_link_libraries(yohados-shell PRIVATE yohados_common)

add_executable(yohados-software-center
    ../applications/software-center/main.cpp
    ../applications/software-center/sc_resources.qrc
)
target_link_libraries(yohados-software-center PRIVATE yohados_common)

add_executable(yohados-utilities
    ../applications/system-utilities/main.cpp
    ../applications/system-utilities/util_resources.qrc
)
target_link_libraries(yohados-utilities PRIVATE yohados_common)

add_executable(yohados-installer
    ../installer/frontend/main.cpp
    ../installer/frontend/installer_resources.qrc
)
target_link_libraries(yohados-installer PRIVATE yohados_common)

option(BUILD_TESTING "Build YOHADOS Qt6 Automated Tests" ON)
if(BUILD_TESTING)
    enable_testing()
    add_executable(yohados-desktop-tests
        tests/test_yohados_desktop.cpp
    )
    target_link_libraries(yohados-desktop-tests PRIVATE yohados_common Qt6::Test)
    add_test(
        NAME YohadosDesktopAndInstallerSuite
        COMMAND yohados-desktop-tests
    )
endif()
