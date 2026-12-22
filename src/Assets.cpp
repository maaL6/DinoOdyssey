#include "Assets.h"

#include "Game_Utils.h"

bool Assets::Load(SDL_Renderer* renderer)
{
	bool success = true;

	auto check = [&](bool loaded, const std::string& path, int error_code)
	{
		if (loaded) return;
		LogError("Can not load " + path, error_code);
		success = false;
	};
	auto music = [&](Mix_Music*& target, const std::string& path)
	{
		target = Mix_LoadMUS(GamePath(path).c_str());
		check(target != nullptr, path, MIX_ERROR);
	};
	auto sound = [&](Mix_Chunk*& target, const std::string& path)
	{
		target = Mix_LoadWAV(GamePath(path).c_str());
		check(target != nullptr, path, MIX_ERROR);
	};
	auto image = [&](LTexture& target, const std::string& path)
	{
		if (!target.LoadFromFile(GamePath(path), renderer)) success = false;
	};

	music(gameMusic, "sound/loop.mp3");
	music(menuMusic, "sound/menu_audio.ogg");
	sound(click, "sound/mouse_click.wav");
	sound(jump, "sound/jump_sound.wav");
	sound(lose, "sound/lose_sound.wav");
	sound(shoot, "sound/shooting_sound.mp3");
	sound(buff, "sound/buff_sound.mp3");

	font = TTF_OpenFont(GamePath("font/pixel_font.ttf").c_str(), 28);
	smallFont = TTF_OpenFont(GamePath("font/pixel_font.ttf").c_str(), 20);
	check(font != nullptr && smallFont != nullptr, "font/pixel_font.ttf", TTF_ERROR);

	image(menu, "images/menu/bgg.png");
	image(menuShade, "images/menu/trans.png");
	image(labtube, "images/menu/labtube.png");
	image(vine, "images/menu/leo.png");
	image(name, "images/menu/name.png");
	image(slider, "images/button/slider.png");
	image(knob, "images/button/knob.png");
	for (int i = 0; i < NUMBER_OF_INSTRUCTION_PAGES; ++i)
		image(help[i], "images/menu/help/" + std::to_string(i + 1) + ".png");
	image(skinSelector[0], "images/skin_selector/all_closed.png");
	for (int i = 1; i <= NUMBER_OF_SKINS; ++i)
		image(skinSelector[i], "images/skin_selector/" + std::to_string(i) + "_open.png");

	image(playButton, "images/button/play.png");
	image(helpButton, "images/button/help.png");
	image(quitButton, "images/button/quit.png");
	image(againButton, "images/button/again.png");
	image(okButton, "images/button/ok_button.png");
	image(closeButton, "images/button/close.png");
	image(settingButton, "images/button/setting.png");
	image(menuButton, "images/button/menu.png");
	image(soundOnButton, "images/button/sound_on.png");
	image(soundOffButton, "images/button/sound_off.png");
	image(pauseButton, "images/button/pause.png");
	image(continueButton, "images/button/continue.png");
	image(backPageButton, "images/button/back.png");

	for (int i = 0; i < BACKGROUND_LAYER; ++i)
		image(background[i], "images/elements/background/" + std::to_string(i + 1) + ".png");
	image(backgroundShade, "images/elements/background/trans.png");
	image(ground, "images/elements/ground.png");
	image(poison, "images/elements/poison.png");
	image(robot, "images/elements/robot.png");
	image(powerUp, "images/elements/buff.png");
	image(key, "images/elements/key.png");
	image(heart, "images/elements/heart.png");
	image(gameOver, "images/elements/endgame.png");

	const char* const dinos[NUMBER_OF_SKINS] = {"default_dino", "pink_dino", "blue_dino", "arcane_dino"};
	const char* const bullets[NUMBER_OF_SKINS] = {"dino tim", "dino hong", "dino xanh bien", "green_dino_bullet"};
	for (int i = 0; i < NUMBER_OF_SKINS; ++i)
	{
		image(character[i], std::string("images/elements/dino_skin/") + dinos[i] + ".png");
		image(bullet[i], std::string("images/elements/bullet_skin/") + bullets[i] + ".png");
	}

	return success;
}

Assets::~Assets()
{
	Mix_FreeMusic(gameMusic);
	Mix_FreeMusic(menuMusic);
	for (Mix_Chunk* chunk : {click, jump, lose, shoot, buff}) Mix_FreeChunk(chunk);
	if (font != nullptr) TTF_CloseFont(font);
	if (smallFont != nullptr) TTF_CloseFont(smallFont);
}
