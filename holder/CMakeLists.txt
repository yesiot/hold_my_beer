cmake_minimum_required(VERSION 3.10)
project(holder)

add_library(holder STATIC src/impl.cpp)
target_include_directories(holder PUBLIC ${CMAKE_CURRENT_SOURCE_DIR}/include)