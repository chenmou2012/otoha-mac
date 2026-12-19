# Otoha 跨前端共享 CMake 模块：统一 Cargo 静态库定位/构建（强制 --locked）与 nlohmann/json 探测。
# 许可证：GPL-3.0-or-later

function(otoha_resolve_cargo_staticlib out_var crate_name lib_stem override_var repo_root)
  if(MSVC)
    set(_lib_filename "${lib_stem}.lib")
  else()
    set(_lib_filename "lib${lib_stem}.a")
  endif()

  if(DEFINED ${override_var} AND EXISTS "${${override_var}}")
    set(_resolved "${${override_var}}")
  elseif(EXISTS "${repo_root}/target/release/${_lib_filename}")
    set(_resolved "${repo_root}/target/release/${_lib_filename}")
  elseif(EXISTS "${repo_root}/target/debug/${_lib_filename}")
    set(_resolved "${repo_root}/target/debug/${_lib_filename}")
  else()
    find_program(_otoha_cargo_bin cargo)
    if(_otoha_cargo_bin)
      message(STATUS "未发现预编译 ${_lib_filename}，正在调用 cargo 自动构建 ${crate_name}...")
      execute_process(
        COMMAND "${_otoha_cargo_bin}" build --release --locked -p "${crate_name}"
        WORKING_DIRECTORY "${repo_root}"
        RESULT_VARIABLE _otoha_cargo_rc
      )
      if(NOT _otoha_cargo_rc EQUAL 0)
        message(FATAL_ERROR "自动构建 crates/${crate_name} 失败（退出码 ${_otoha_cargo_rc}）")
      endif()
      set(_resolved "${repo_root}/target/release/${_lib_filename}")
    else()
      message(FATAL_ERROR "未找到 ${_lib_filename} 且系统无 cargo；请先运行 cargo build --release --locked -p ${crate_name} 或通过 -D${override_var} 指定路径")
    endif()
  endif()

  set(${out_var} "${_resolved}" PARENT_SCOPE)
endfunction()

function(otoha_link_nlohmann_json target_name scope repo_root required)
  if(TARGET nlohmann_json::nlohmann_json)
    target_link_libraries(${target_name} ${scope} nlohmann_json::nlohmann_json)
  elseif(DEFINED JSON_INCLUDE_DIR AND EXISTS "${JSON_INCLUDE_DIR}")
    target_include_directories(${target_name} ${scope} "${JSON_INCLUDE_DIR}")
  elseif(EXISTS "/usr/include/nlohmann/json.hpp")
    target_include_directories(${target_name} ${scope} "/usr/include")
  elseif(EXISTS "${repo_root}/.deps/json.hpp")
    target_include_directories(${target_name} ${scope} "${repo_root}/.deps")
  elseif(required)
    message(FATAL_ERROR "未找到 nlohmann/json.hpp，请安装 nlohmann-json 开发包或通过 -DJSON_INCLUDE_DIR 指定路径")
  endif()
endfunction()
