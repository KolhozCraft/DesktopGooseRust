cmake_minimum_required(VERSION 3.20)
project(MyMod CXX)
set(CMAKE_CXX_STANDARD 17)

add_library(my_mod SHARED src/mod.cpp)
target_include_directories(my_mod PRIVATE include)
set_target_properties(my_mod PROPERTIES PREFIX "" OUTPUT_NAME "my-mod")  # -> my-mod.dll

# Optional: -DGOOSE_MODS=C:/path/to/goose/mods copies the dll there after each build
if(GOOSE_MODS)
  add_custom_command(TARGET my_mod POST_BUILD
    COMMAND ${CMAKE_COMMAND} -E make_directory "${GOOSE_MODS}"
    COMMAND ${CMAKE_COMMAND} -E copy $<TARGET_FILE:my_mod> "${GOOSE_MODS}")
endif()
