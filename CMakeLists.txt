cmake_minimum_required(VERSION 3.16)
project(DinoOdyssey CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
if(NOT CMAKE_BUILD_TYPE AND NOT CMAKE_CONFIGURATION_TYPES)
  set(CMAKE_BUILD_TYPE Release)
endif()
if(NOT MSVC)
  add_compile_options(-Wall -Wextra)
endif()

# The rules of the game do not need SDL, and neither do their tests.
enable_testing()
add_executable(world_test tests/world_test.cpp src/World.cpp)
add_test(NAME world_test COMMAND world_test)

# Recent SDL packages come with CMake files, older ones only with pkg-config files.
find_package(SDL2 QUIET)
find_package(SDL2_image QUIET)
find_package(SDL2_mixer QUIET)
find_package(SDL2_ttf QUIET)
if(TARGET SDL2::SDL2 AND TARGET SDL2_image::SDL2_image AND TARGET SDL2_mixer::SDL2_mixer AND TARGET SDL2_ttf::SDL2_ttf)
  set(SDL_LIBRARIES SDL2_image::SDL2_image SDL2_mixer::SDL2_mixer SDL2_ttf::SDL2_ttf SDL2::SDL2)
  if(TARGET SDL2::SDL2main)
    list(INSERT SDL_LIBRARIES 0 SDL2::SDL2main)
  endif()
else()
  find_package(PkgConfig QUIET)
  if(PKG_CONFIG_FOUND)
    pkg_check_modules(SDL_PACKAGES IMPORTED_TARGET sdl2 SDL2_image SDL2_mixer SDL2_ttf)
  endif()
  if(NOT SDL_PACKAGES_FOUND)
    message(WARNING "SDL2, SDL2_image, SDL2_mixer or SDL2_ttf was not found: only the tests will be built, not the game.")
    return()
  endif()
  set(SDL_LIBRARIES PkgConfig::SDL_PACKAGES)
endif()

add_executable(DinoOdyssey
  src/main.cpp
  src/App.cpp
  src/Assets.cpp
  src/Button.cpp
  src/Game_Base.cpp
  src/Game_Utils.cpp
  src/LTexture.cpp
  src/Story.cpp
  src/World.cpp)

target_link_libraries(DinoOdyssey PRIVATE ${SDL_LIBRARIES})

# The sources include <SDL2/SDL.h>, while some SDL packages only expose the folder that
# directly contains SDL.h.
find_path(SDL2_PARENT_INCLUDE_DIR SDL2/SDL.h)
if(SDL2_PARENT_INCLUDE_DIR)
  target_include_directories(DinoOdyssey SYSTEM PRIVATE ${SDL2_PARENT_INCLUDE_DIR})
endif()
