cmake_minimum_required(VERSION 3.18)
project(fcitx5-otoha VERSION 0.5.0 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

include(GNUInstallDirs)
enable_testing()

find_package(Fcitx5Core 5.1 REQUIRED)
find_package(nlohmann_json QUIET)

# 复用跨前端共享静态库 otoha_common（IPC 客户端 + LiveConfig/UTF-8 公共核心）
add_subdirectory("${CMAKE_CURRENT_SOURCE_DIR}/../common" "${CMAKE_CURRENT_BINARY_DIR}/otoha_common")

# 仅链接公开稳定的 Fcitx5Core、otoha_common 与单头文件 nlohmann/json，零 librime 依赖。
add_library(otoha MODULE
    otoha_engine.cpp
    otoha_panel.cpp
    otoha_key_handler.cpp
)
set_target_properties(otoha PROPERTIES
    PREFIX "lib"
    OUTPUT_NAME "otoha"
    CXX_VISIBILITY_PRESET hidden
    VISIBILITY_INLINES_HIDDEN ON
)
target_include_directories(otoha PRIVATE
    "${CMAKE_CURRENT_SOURCE_DIR}"
)
target_link_libraries(otoha PRIVATE Fcitx5::Core otoha_common ${CMAKE_DL_LIBS})
if(NOT APPLE AND NOT WIN32)
    # 静态链接 Rust 共享库 otoha-session 时回收未引用代码段、隐藏内部符号，并在 Release 构建剔除标准库调试段
    target_link_options(otoha PRIVATE
        -Wl,--gc-sections
        -Wl,--exclude-libs,ALL
        $<$<CONFIG:Release>:-Wl,--strip-debug>
    )
endif()

include("${CMAKE_CURRENT_SOURCE_DIR}/../cmake/OtohaCommon.cmake")
set(_otoha_repo_root "${CMAKE_CURRENT_SOURCE_DIR}/../..")

otoha_resolve_build_version(_otoha_build_ver _otoha_git_commit "${PROJECT_VERSION}" "${_otoha_repo_root}")
target_compile_definitions(otoha PRIVATE
    OTOHA_BUILD_VERSION="${_otoha_build_ver}"
    OTOHA_GIT_COMMIT="${_otoha_git_commit}"
)

otoha_link_nlohmann_json(otoha PRIVATE "${_otoha_repo_root}" TRUE)

# 标准 Fcitx5 插件与输入法清单安装路径
install(TARGETS otoha DESTINATION "${CMAKE_INSTALL_LIBDIR}/fcitx5")
install(FILES otoha-addon.conf
    DESTINATION "${CMAKE_INSTALL_DATADIR}/fcitx5/addon"
    RENAME otoha.conf
)
install(FILES otoha-im.conf
    DESTINATION "${CMAKE_INSTALL_DATADIR}/fcitx5/inputmethod"
    RENAME otoha.conf
)

# 隔离无头 Fcitx5 集成测试（加载真实的 libotoha.so 与 testfrontend，不触碰宿主桌面）
option(BUILD_TESTING "构建无头 Fcitx5 集成测试" ON)
if(BUILD_TESTING)
    add_executable(test_ipc_autostart test_ipc_autostart.cpp)
    target_link_libraries(test_ipc_autostart PRIVATE otoha_common)
    add_test(NAME test_ipc_autostart COMMAND test_ipc_autostart)

    add_executable(test_common_utils test_common_utils.cpp)
    target_link_libraries(test_common_utils PRIVATE otoha_common)
    add_test(NAME test_common_utils COMMAND test_common_utils)

    find_package(Fcitx5ModuleTestFrontend QUIET)
    if(Fcitx5ModuleTestFrontend_FOUND)
        add_executable(test_fcitx5_otoha test_fcitx5_otoha.cpp)
        target_link_libraries(test_fcitx5_otoha PRIVATE Fcitx5::Core Fcitx5::Module::TestFrontend)
        target_compile_definitions(test_fcitx5_otoha PRIVATE
            OTOHA_TEST_BUILD_DIR="${CMAKE_CURRENT_BINARY_DIR}"
            OTOHA_TEST_SOURCE_DIR="${CMAKE_CURRENT_SOURCE_DIR}"
        )
        otoha_link_nlohmann_json(test_fcitx5_otoha PRIVATE "${_otoha_repo_root}" TRUE)
        add_test(NAME test_fcitx5_otoha COMMAND test_fcitx5_otoha)
        add_test(NAME test_fcitx5_otoha_multi COMMAND test_fcitx5_otoha --multi)
    endif()
endif()
