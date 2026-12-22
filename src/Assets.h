#ifndef ASSETS_H_
#define ASSETS_H_

#include "LTexture.h"
#include "Story.h"

// Every image, sound and font of the game. Freed together by the destructor, which must
// run before the renderer and the SDL subsystems are closed.
struct Assets
{
	Assets() = default;
	~Assets();

	Assets(const Assets&) = delete;
	Assets& operator=(const Assets&) = delete;

	bool Load(SDL_Renderer* renderer);

	Mix_Music* gameMusic = nullptr;
	Mix_Music* menuMusic = nullptr;
	Mix_Chunk* click = nullptr;
	Mix_Chunk* jump = nullptr;
	Mix_Chunk* lose = nullptr;
	Mix_Chunk* shoot = nullptr;
	Mix_Chunk* buff = nullptr;
	TTF_Font* font = nullptr;
	TTF_Font* smallFont = nullptr;

	// Menu
	LTexture menu, menuShade, labtube, vine, name;
	LTexture slider, knob;
	LTexture help[NUMBER_OF_INSTRUCTION_PAGES];
	LTexture skinSelector[NUMBER_OF_SKINS + 1];  // 0: nothing selected

	// Buttons
	LTexture playButton, helpButton, quitButton, againButton, okButton;
	LTexture closeButton, settingButton, menuButton, soundOnButton, soundOffButton;
	LTexture pauseButton, continueButton, backPageButton;

	// Game
	LTexture background[BACKGROUND_LAYER], backgroundShade;
	LTexture ground, poison, robot, powerUp, key, heart, gameOver;
	LTexture character[NUMBER_OF_SKINS], bullet[NUMBER_OF_SKINS];
	LTexture scoreText, highScoreText, ammoText, keyText, messageText;
	LTexture memoryTitle, memoryLines[MAX_MEMORY_LINES], memoryPage;
};

#endif
