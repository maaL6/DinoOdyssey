#ifndef GAME_BASE_
#define GAME_BASE_

#include <SDL2/SDL.h>
#include <SDL2/SDL_image.h>
#include <SDL2/SDL_mixer.h>
#include <SDL2/SDL_ttf.h>
#include <string>

#define SDL_ERROR 1
#define IMG_ERROR 2
#define MIX_ERROR 3
#define TTF_ERROR 4

#define ANY_CHANNEL -1
#define LOOP_FOREVER -1
#define NO_LOOP 0

const char* const WINDOW_TITLE = "Dino Odyssey";

const int SCREEN_WIDTH = 800;
const int SCREEN_HEIGHT = 500;

const int BULLET_POSX = 20;
const int BULLET_POSY = 15;
const int BULLET_COUNT_POSX = 100;
const int HUD_TEXT_POSY = 15;
const int KEY_ICON_POSX = 40;
const int KEY_ICON_POSY = 45;
const int KEY_ICON_SIZE = 50;
const int KEY_COUNT_POSY = 55;
const int HIGH_SCORE_RIGHT = 735;  // the score line grows to the left from here
const int SCORE_SPACING = 10;
const int REMAINING_HEARTS_POSX = 20;
const int REMAINING_HEARTS_POSY = 425;

const int SLIDER_START_X = 60;
const int SLIDER_END_X = 60 + 170;
const int SLIDER_Y = 465;
const int SLIDER_UNMUTE_X = 150;
const int KNOB_SIZE = 40;

const int NUMBER_OF_INSTRUCTION_PAGES = 4;
const int NUMBER_OF_SKINS = 4;
const int RUNNING_FRAMES = 4;
const int LABTUBE_FRAMES = 3;
const int BACKGROUND_LAYER = 9;

// How fast each background layer scrolls compared with the ground.
const double LAYER_SPEED[BACKGROUND_LAYER] = {0.0, 0.05, 0.10, 0.15, 0.20, 0.25, 0.30, 0.35, 0.40};

void LogError(const std::string& msg, int error_code = SDL_ERROR);

#endif
