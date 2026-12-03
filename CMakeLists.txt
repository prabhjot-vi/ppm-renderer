cmake_minimum_required(VERSION 4.0)

project(ppm-renderer)

set(CXX_STANDARD 23)
set(CXX_STANDARD_REQUIRED TRUE)

add_executable( ${PROJECT_NAME}
    src/main.cpp
)