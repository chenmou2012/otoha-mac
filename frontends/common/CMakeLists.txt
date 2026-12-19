# Otoha 跨前端共享 C++ 核心静态库（供 fcitx5-otoha 与 librime-otoha 共用）
# 静态链接零外部依赖 Rust 共享库 otoha-session，保证三端规则、标点、光标与 IPC 超时策略完全一致。
# 许可证：GPL-3.0-or-later

cmake_minimum_required(VERSION 3.18)

if(NOT TARGET otoha_common)
  add_library(otoha_common STATIC
    "${CMAKE_CURRENT_LIST_DIR}/ipc_client.cpp"
    "${CMAKE_CURRENT_LIST_DIR}/runtime_autostart.cpp"
    "${CMAKE_CURRENT_LIST_DIR}/client_core.cpp"
    "${CMAKE_CURRENT_LIST_DIR}/preedit_utils.cpp"
  )
  set_target_properties(otoha_common PROPERTIES
    POSITION_INDEPENDENT_CODE ON
    CXX_STANDARD 17
    CXX_STANDARD_REQUIRED ON
  )
  target_include_directories(otoha_common PUBLIC
    "${CMAKE_CURRENT_LIST_DIR}"
    "${CMAKE_CURRENT_LIST_DIR}/../../crates/otoha-session/include"
  )

  # 定位或按需编译零外部依赖 Rust 静态库 otoha-session（复用共享 CMake 模块）
  set(_otoha_repo_root "${CMAKE_CURRENT_LIST_DIR}/../..")
  include("${CMAKE_CURRENT_LIST_DIR}/../cmake/OtohaCommon.cmake")
  otoha_resolve_cargo_staticlib(_otoha_session_resolved otoha-session otoha_session OTOHA_SESSION_LIB "${_otoha_repo_root}")

  target_link_libraries(otoha_common PUBLIC "${_otoha_session_resolved}")
  otoha_link_nlohmann_json(otoha_common PUBLIC "${_otoha_repo_root}" FALSE)

  if(WIN32)
    target_link_libraries(otoha_common PUBLIC advapi32 bcrypt ntdll userenv ws2_32)
    if(MSVC)
      target_compile_options(otoha_common PRIVATE /utf-8)
    endif()
  else()
    target_link_libraries(otoha_common PUBLIC ${CMAKE_DL_LIBS} pthread m)
  endif()
endif()
