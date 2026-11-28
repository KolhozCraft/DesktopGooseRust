cmake_minimum_required(VERSION 3.20)
project(GooseDesktop CXX)
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

include(FetchContent)
FetchContent_Declare(Corrosion
    GIT_REPOSITORY https://github.com/corrosion-rs/corrosion.git
    GIT_TAG v0.5.1)
FetchContent_MakeAvailable(Corrosion)

# Rust: simulation core (staticlib) + example Rust mod (cdylib)
corrosion_import_crate(MANIFEST_PATH goose-core/Cargo.toml)
corrosion_import_crate(MANIFEST_PATH mods/example-hat/Cargo.toml)

# C++: host exe
add_executable(goose WIN32 host/main.cpp host/overlay.cpp host/popups.cpp)
target_compile_definitions(goose PRIVATE UNICODE _UNICODE)
target_link_libraries(goose PRIVATE goose_core d2d1 dwrite gdiplus dxguid winmm user32 gdi32 shell32 ole32)

# C++: example mod -> mods/example-bowtie.dll
add_library(example_bowtie SHARED mods/example-bowtie-cpp/bowtie.cpp)
set_target_properties(example_bowtie PROPERTIES PREFIX "" OUTPUT_NAME "example-bowtie")

# Lay out <exe dir>/{config.goos, mods/*.dll}
add_custom_command(TARGET goose POST_BUILD
    COMMAND ${CMAKE_COMMAND} -E make_directory $<TARGET_FILE_DIR:goose>/mods
    COMMAND ${CMAKE_COMMAND} -E copy ${CMAKE_SOURCE_DIR}/assets/config.goos $<TARGET_FILE_DIR:goose>/config.goos
    COMMAND ${CMAKE_COMMAND} -E copy_directory ${CMAKE_SOURCE_DIR}/assets/Assets $<TARGET_FILE_DIR:goose>/Assets
    COMMAND ${CMAKE_COMMAND} -E copy $<TARGET_FILE:example_hat> $<TARGET_FILE_DIR:goose>/mods/
    COMMAND ${CMAKE_COMMAND} -E copy $<TARGET_FILE:example_bowtie> $<TARGET_FILE_DIR:goose>/mods/)
add_dependencies(goose example_hat example_bowtie)
