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

# 解析统一构建版本号（<workspace SemVer>[+g<7位hash>[.dirty]]），与 Rust build_version_support.rs 规则一致。
function(otoha_resolve_build_version out_version_var out_commit_var fallback_version repo_root)
  set(_base_ver "${fallback_version}")
  set(_root_cargo "${repo_root}/Cargo.toml")
  if(EXISTS "${_root_cargo}")
    set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS "${_root_cargo}")
    file(READ "${_root_cargo}" _cargo_txt)
    if(_cargo_txt MATCHES "\\[workspace\\.package\\][^\[]*version[ \t]*=[ \t]*\"([^\"]+)\"")
      set(_base_ver "${CMAKE_MATCH_1}")
    endif()
  endif()

  # 追踪 .git 元数据文件，提交或暂存区变动时自动触发重新配置
  set(_dot_git "${repo_root}/.git")
  set(_git_dir "")
  if(IS_DIRECTORY "${_dot_git}")
    set(_git_dir "${_dot_git}")
  elseif(EXISTS "${_dot_git}")
    file(READ "${_dot_git}" _gitfile_txt)
    string(STRIP "${_gitfile_txt}" _gitfile_txt)
    if(_gitfile_txt MATCHES "^gitdir:[ \t]*(.+)$")
      set(_git_rel "${CMAKE_MATCH_1}")
      if(IS_ABSOLUTE "${_git_rel}")
        set(_git_dir "${_git_rel}")
      else()
        set(_git_dir "${repo_root}/${_git_rel}")
      endif()
    endif()
  endif()

  if(_git_dir)
    if(EXISTS "${_git_dir}/HEAD")
      set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS "${_git_dir}/HEAD")
      file(READ "${_git_dir}/HEAD" _head_txt)
      string(STRIP "${_head_txt}" _head_txt)
      if(_head_txt MATCHES "^ref:[ \t]*(.+)$")
        set(_ref_rel "${CMAKE_MATCH_1}")
        if(EXISTS "${_git_dir}/${_ref_rel}")
          set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS "${_git_dir}/${_ref_rel}")
        endif()
      endif()
    endif()
    if(EXISTS "${_git_dir}/packed-refs")
      set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS "${_git_dir}/packed-refs")
    endif()
    if(EXISTS "${_git_dir}/index")
      set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS "${_git_dir}/index")
    endif()
  endif()

  set(_raw_commit "")
  set(_dirty FALSE)
  if(DEFINED OTOHA_GIT_COMMIT AND NOT "${OTOHA_GIT_COMMIT}" STREQUAL "")
    set(_raw_commit "${OTOHA_GIT_COMMIT}")
    if(DEFINED OTOHA_GIT_DIRTY AND OTOHA_GIT_DIRTY)
      set(_dirty TRUE)
    elseif(DEFINED ENV{OTOHA_GIT_DIRTY} AND "$ENV{OTOHA_GIT_DIRTY}" MATCHES "^(1|true|TRUE|yes|YES)$")
      set(_dirty TRUE)
    endif()
  elseif(DEFINED ENV{OTOHA_GIT_COMMIT} AND NOT "$ENV{OTOHA_GIT_COMMIT}" STREQUAL "")
    set(_raw_commit "$ENV{OTOHA_GIT_COMMIT}")
    if(DEFINED ENV{OTOHA_GIT_DIRTY} AND "$ENV{OTOHA_GIT_DIRTY}" MATCHES "^(1|true|TRUE|yes|YES)$")
      set(_dirty TRUE)
    endif()
  elseif(_git_dir)
    find_program(_otoha_git_bin git)
    if(_otoha_git_bin)
      execute_process(
        COMMAND "${_otoha_git_bin}" rev-parse --short=7 HEAD
        WORKING_DIRECTORY "${repo_root}"
        OUTPUT_VARIABLE _git_sha
        OUTPUT_STRIP_TRAILING_WHITESPACE
        ERROR_QUIET
        RESULT_VARIABLE _git_rc
      )
      if(_git_rc EQUAL 0)
        set(_raw_commit "${_git_sha}")
        execute_process(
          COMMAND "${_otoha_git_bin}" status --porcelain --untracked-files=no
          WORKING_DIRECTORY "${repo_root}"
          OUTPUT_VARIABLE _git_st
          OUTPUT_STRIP_TRAILING_WHITESPACE
          ERROR_QUIET
          RESULT_VARIABLE _git_st_rc
        )
        if(_git_st_rc EQUAL 0 AND NOT "${_git_st}" STREQUAL "")
          set(_dirty TRUE)
        endif()
      endif()
    endif()
  endif()

  string(STRIP "${_raw_commit}" _raw_commit)
  string(TOLOWER "${_raw_commit}" _raw_commit)
  string(LENGTH "${_raw_commit}" _commit_len)
  set(_short_sha "")
  set(_build_ver "${_base_ver}")
  if(_raw_commit MATCHES "^[0-9a-f]+$" AND NOT _commit_len LESS 7 AND NOT _commit_len GREATER 40)
    string(SUBSTRING "${_raw_commit}" 0 7 _short_sha)
    if(_dirty)
      set(_build_ver "${_base_ver}+g${_short_sha}.dirty")
    else()
      set(_build_ver "${_base_ver}+g${_short_sha}")
    endif()
  endif()

  message(STATUS "Otoha 构建版本：${_build_ver}")
  set(${out_version_var} "${_build_ver}" PARENT_SCOPE)
  set(${out_commit_var} "${_short_sha}" PARENT_SCOPE)
endfunction()
