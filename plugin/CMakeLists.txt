# Sonnet plugin "Harper". Build:
#   cargo build --release            (in harper-sonnet/, makes target/release/libharper_sonnet.a)
#   cmake -S plugin -B build && cmake --build build
# Result: build/sonnet_harper.so -> install into <dir>/kf6/sonnet/ with <dir> in QT_PLUGIN_PATH.
# SPDX-License-Identifier: Apache-2.0
cmake_minimum_required(VERSION 3.20)
project(sonnet_harper LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_AUTOMOC ON)

find_package(Qt6 REQUIRED COMPONENTS Core)

# No kf6-sonnet-devel needed: the runtime library exports the classes the
# vendored private headers declare.
find_library(SONNET_CORE_LIBRARY NAMES KF6SonnetCore libKF6SonnetCore.so.6 REQUIRED)

# The headers in sonnet/ are copies of Sonnet's private headers. Sonnet does
# not keep them stable (KF 6.32 changed isCorrect and suggest to QStringView),
# so building against another version may give a plugin that does not load.
# These are the Sonnet versions whose headers are identical to the copies;
# for any other version compare the headers of that Sonnet tag first.
set(SONNET_HEADERS_VERSIONS "6.32" "6.33")
get_filename_component(_sonnet_real "${SONNET_CORE_LIBRARY}" REALPATH)
if(_sonnet_real MATCHES "\\.so\\.([0-9]+\\.[0-9]+)")
    set(SONNET_RUNTIME_VERSION "${CMAKE_MATCH_1}")
    if(NOT SONNET_RUNTIME_VERSION IN_LIST SONNET_HEADERS_VERSIONS)
        message(WARNING "Installed Sonnet is ${SONNET_RUNTIME_VERSION}, the headers in plugin/sonnet/ are checked "
                        "for ${SONNET_HEADERS_VERSIONS}. The plugin may not load; check it with plugintest or "
                        "harper-sonnet-check after building.")
    else()
        message(STATUS "Sonnet ${SONNET_RUNTIME_VERSION} matches the headers in plugin/sonnet/")
    endif()
endif()

set(HARPER_SONNET_LIB "${CMAKE_CURRENT_SOURCE_DIR}/../target/release/libharper_sonnet.a"
    CACHE FILEPATH "Rust static library from cargo build --release")
if(NOT EXISTS "${HARPER_SONNET_LIB}")
    message(FATAL_ERROR "Build the Rust core first: cargo build --release (missing ${HARPER_SONNET_LIB})")
endif()

qt_add_plugin(sonnet_harper SHARED CLASS_NAME HarperClient)
set_target_properties(sonnet_harper PROPERTIES PREFIX "")
target_sources(sonnet_harper PRIVATE harperclient.cpp harperdict.cpp)
target_include_directories(sonnet_harper PRIVATE ${CMAKE_CURRENT_SOURCE_DIR} ${CMAKE_CURRENT_SOURCE_DIR}/sonnet)
target_link_libraries(sonnet_harper PRIVATE Qt6::Core ${SONNET_CORE_LIBRARY} "${HARPER_SONNET_LIB}" pthread dl m)
# Keep the Rust symbols private to the plugin.
target_link_options(sonnet_harper PRIVATE "LINKER:--exclude-libs,ALL")

# Smoke test that loads the built plugin like Sonnet does (no KDE session needed).
add_executable(plugintest test/plugintest.cpp)
target_include_directories(plugintest PRIVATE ${CMAKE_CURRENT_SOURCE_DIR}/sonnet)
target_link_libraries(plugintest PRIVATE Qt6::Core ${SONNET_CORE_LIBRARY})

# ctest runs plugintest with its own personal dictionary and cache in the
# build directory. It needs harper-sk.wasm; without it the test is skipped.
enable_testing()
set(HARPER_SONNET_TEST_PLUGIN_DIR "$ENV{HOME}/.config/harper/plugins"
    CACHE PATH "Directory with harper-sk.wasm for ctest")
set(_test_home "${CMAKE_CURRENT_BINARY_DIR}/test-home")
add_test(NAME plugintest-clean COMMAND ${CMAKE_COMMAND} -E rm -rf "${_test_home}")
set_tests_properties(plugintest-clean PROPERTIES FIXTURES_SETUP clean_home)
add_test(NAME plugintest COMMAND plugintest $<TARGET_FILE:sonnet_harper>)
set_tests_properties(plugintest PROPERTIES
    FIXTURES_REQUIRED clean_home
    SKIP_RETURN_CODE 77
    ENVIRONMENT "HARPER_SONNET_PLUGIN_DIR=${HARPER_SONNET_TEST_PLUGIN_DIR};HARPER_SONNET_USER_DICT=${_test_home}/dictionary.txt;XDG_CACHE_HOME=${_test_home}/cache")

# Login check: does the installed plugin still load after a KDE Frameworks
# update? Shows a notification when not (see README).
add_executable(harper-sonnet-check test/check.cpp)
target_link_libraries(harper-sonnet-check PRIVATE Qt6::Core)
