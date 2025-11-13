cmake_minimum_required(VERSION 3.10)
project(cpp-holder)

add_library(cpp-holder STATIC src/impl.cpp)
target_include_directories(cpp-holder PUBLIC ${CMAKE_CURRENT_SOURCE_DIR}/include)