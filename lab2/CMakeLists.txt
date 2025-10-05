cmake_minimum_required(VERSION 4.0)
project(Lab2 LANGUAGES CXX)

set(CMAKE_EXPORT_COMPILE_COMMANDS ON)
set(CMAKE_CXX_COMPILER "clang++")

find_package(PostgreSQL REQUIRED)
set(SOURCE_EXE ./Main.cc)
add_executable(Exe ${SOURCE_EXE})
target_include_directories(Exe PRIVATE ${PQ_INCLUDE_DIR})
target_link_libraries(Exe PRIVATE PostgreSQL::PostgreSQL)
