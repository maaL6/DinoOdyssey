#include "Game_Base.h"

#include <iostream>

void LogError(const std::string& msg, int error_code)
{
	const char* detail = "";
	if (error_code == SDL_ERROR) detail = SDL_GetError();
	if (error_code == IMG_ERROR) detail = IMG_GetError();
	if (error_code == MIX_ERROR) detail = Mix_GetError();
	if (error_code == TTF_ERROR) detail = TTF_GetError();
	std::cout << msg << ": " << detail << std::endl;
}
