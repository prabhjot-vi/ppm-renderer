cmake_minimum_required(VERSION 4.0)

project(ppm-renderer)

set(CMAKE_C_STANDARD 17)
set(CMAKE_C_STANDARD_REQUIRED ON)

add_executable( ${PROJECT_NAME}
    src/main.c
)