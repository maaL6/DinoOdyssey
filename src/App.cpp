#include "App.h"

#include <algorithm>
#include <cmath>
#include <random>

#include "Game_Utils.h"

namespace {

const SDL_Color TEXT_COLOR = {255, 255, 255, 150};
const SDL_Color STORY_COLOR = {190, 255, 240, 255};
const SDL_Color KEY_COLOR = {255, 235, 130, 255};
const char* const HIGH_SCORE_FILE = "high_score.txt";
const char* const MEMORIES_FILE = "memories.txt";
const double MESSAGE_SECONDS = 2.5;

const float PLAYER_SPRITE_SIZE = 100;
const float OBSTACLE_SPRITE_SIZE = 70;
const float GROUND_SPRITE_HEIGHT = 10;
const float PIXELS_PER_RUNNING_FRAME = 22.5f;
const Uint32 LABTUBE_FRAME_MS = 200;
const int BLINK_TICKS = 6;
const int HURT_FLASH_TICKS = 15;
const int HURT_FLASH_ALPHA = 60;

SDL_Rect Frame(const LTexture& sheet, int index, int count)
{
	int width = sheet.GetWidth() / count;
	return {width * index, 0, width, sheet.GetHeight()};
}

}  // namespace

bool App::Init()
{
	if (SDL_Init(SDL_INIT_VIDEO | SDL_INIT_AUDIO) < 0)
	{
		LogError("Can not initialize SDL");
		return false;
	}
	SDL_SetHint(SDL_HINT_RENDER_SCALE_QUALITY, "1");

	window = SDL_CreateWindow(WINDOW_TITLE, SDL_WINDOWPOS_UNDEFINED, SDL_WINDOWPOS_UNDEFINED,
	                          SCREEN_WIDTH, SCREEN_HEIGHT, SDL_WINDOW_SHOWN);
	if (window == nullptr)
	{
		LogError("Can not create window");
		return false;
	}

	renderer = SDL_CreateRenderer(window, -1, SDL_RENDERER_ACCELERATED | SDL_RENDERER_PRESENTVSYNC);
	if (renderer == nullptr) renderer = SDL_CreateRenderer(window, -1, 0);
	if (renderer == nullptr)
	{
		LogError("Can not create renderer");
		return false;
	}
	SDL_SetRenderDrawBlendMode(renderer, SDL_BLENDMODE_BLEND);
	SDL_RendererInfo info;
	hasVsync = SDL_GetRendererInfo(renderer, &info) == 0 && (info.flags & SDL_RENDERER_PRESENTVSYNC);

	if (!(IMG_Init(IMG_INIT_PNG) & IMG_INIT_PNG))
	{
		LogError("Can not initialize SDL_image", IMG_ERROR);
		return false;
	}
	if (Mix_OpenAudio(44100, MIX_DEFAULT_FORMAT, 2, 2048) < 0)
	{
		LogError("Can not initialize SDL_mixer", MIX_ERROR);
		return false;
	}
	if (TTF_Init() == -1)
	{
		LogError("Can not initialize SDL_ttf", TTF_ERROR);
		return false;
	}

	assets = std::make_unique<Assets>();
	if (!assets->Load(renderer)) return false;

	SetVolumeSlider(volumeSliderX);
	memories = std::max(0, std::min(LoadNumber(GamePath(MEMORIES_FILE)), static_cast<int>(STORY.size())));
	return true;
}

App::~App()
{
	assets.reset();
	if (renderer != nullptr) SDL_DestroyRenderer(renderer);
	if (window != nullptr) SDL_DestroyWindow(window);
	if (TTF_WasInit()) TTF_Quit();
	Mix_CloseAudio();
	Mix_Quit();
	IMG_Quit();
	SDL_Quit();
}

void App::Run()
{
	Screen screen = Screen::Menu;
	while (screen != Screen::Quit)
	{
		EnterScreen();
		switch (screen)
		{
		case Screen::Menu: screen = RunMenu(); break;
		case Screen::Help: screen = RunHelp(); break;
		case Screen::SkinSelector: screen = RunSkinSelector(); break;
		case Screen::Memories: screen = RunMemories(); break;
		case Screen::Playing: screen = RunGame(); break;
		case Screen::GameOver: screen = RunGameOver(); break;
		case Screen::Quit: break;
		}
	}
}

// Tells the new screen where the mouse already is, so its buttons light up correctly
// before the mouse moves.
void App::EnterScreen()
{
	SDL_Event e;
	SDL_zero(e);
	e.type = SDL_MOUSEMOTION;
	SDL_GetMouseState(&e.motion.x, &e.motion.y);
	SDL_PushEvent(&e);
}

Screen App::RunMenu()
{
	PlayMusic(assets->menuMusic);
	bool draggingSlider = false;

	while (true)
	{
		SDL_Event e;
		while (SDL_PollEvent(&e) != 0)
		{
			if (e.type == SDL_QUIT || Clicked(closeButton, e)) return Screen::Quit;
			if (Clicked(playButton, e)) return Screen::Playing;
			if (Clicked(helpButton, e)) return Screen::Help;
			if (Clicked(settingButton, e)) return Screen::SkinSelector;
			if (Clicked(memoriesButton, e)) return Screen::Memories;
			if (Clicked(soundButton, e))
				SetVolumeSlider(volume > 0 ? SLIDER_START_X : SLIDER_UNMUTE_X);

			if (e.type == SDL_MOUSEBUTTONDOWN && e.button.button == SDL_BUTTON_LEFT &&
			    std::abs(e.button.y - SLIDER_Y) <= 10 && e.button.x >= SLIDER_START_X && e.button.x <= SLIDER_END_X)
			{
				draggingSlider = true;
				SetVolumeSlider(e.button.x);
			}
			if (e.type == SDL_MOUSEBUTTONUP) draggingSlider = false;
			if (e.type == SDL_MOUSEMOTION && draggingSlider) SetVolumeSlider(e.motion.x);
		}

		assets->menu.Render(0, 0, renderer);
		assets->menuShade.Render(0, 0, renderer);
		SDL_Rect labtube = Frame(assets->labtube, SDL_GetTicks() / LABTUBE_FRAME_MS % LABTUBE_FRAMES, LABTUBE_FRAMES);
		assets->labtube.Render(0, 0, renderer, &labtube);
		assets->vine.Render(0, 0, renderer);
		assets->name.Render(0, 0, renderer);

		soundButton.Render(renderer, volume > 0 ? assets->soundOnButton : assets->soundOffButton);
		closeButton.Render(renderer, assets->closeButton);
		settingButton.Render(renderer, assets->settingButton);
		memoriesButton.Render(renderer, assets->menuButton);
		playButton.Render(renderer, assets->playButton);
		helpButton.Render(renderer, assets->helpButton);

		assets->slider.RenderTo({SLIDER_START_X, SLIDER_Y - 5, SLIDER_END_X - SLIDER_START_X, 13}, renderer);
		assets->knob.RenderTo({volumeSliderX - KNOB_SIZE / 2.0f, SLIDER_Y - KNOB_SIZE / 2.0f + 2, KNOB_SIZE, KNOB_SIZE}, renderer);
		Present();
	}
}

Screen App::RunHelp()
{
	int page = 0;
	while (true)
	{
		SDL_Event e;
		while (SDL_PollEvent(&e) != 0)
		{
			if (e.type == SDL_QUIT) return Screen::Quit;
			if (Clicked(leaveButton, e)) return Screen::Menu;
			if (Clicked(nextPageButton, e)) page = std::min(page + 1, NUMBER_OF_INSTRUCTION_PAGES - 1);
			if (Clicked(backPageButton, e)) page = std::max(page - 1, 0);
		}

		assets->help[page].Render(0, 0, renderer);
		nextPageButton.Render(renderer, assets->continueButton);
		backPageButton.Render(renderer, assets->backPageButton);
		leaveButton.Render(renderer, assets->closeButton);
		Present();
	}
}

Screen App::RunSkinSelector()
{
	const SDL_Rect tubes[NUMBER_OF_SKINS] = {{60, 0, 125, 360}, {244, 0, 125, 360}, {429, 0, 125, 360}, {616, 0, 125, 360}};
	int hoveredSkin = 0;

	while (true)
	{
		SDL_Event e;
		while (SDL_PollEvent(&e) != 0)
		{
			if (e.type == SDL_QUIT) return Screen::Quit;
			if (Clicked(leaveButton, e)) return Screen::Menu;
			if (Clicked(okButton, e)) return Screen::Playing;

			if (e.type != SDL_MOUSEMOTION && e.type != SDL_MOUSEBUTTONDOWN) continue;
			SDL_Point mouse = {e.motion.x, e.motion.y};
			if (e.type == SDL_MOUSEBUTTONDOWN) mouse = {e.button.x, e.button.y};
			hoveredSkin = 0;
			for (int i = 0; i < NUMBER_OF_SKINS; ++i)
				if (SDL_PointInRect(&mouse, &tubes[i])) hoveredSkin = i + 1;
			if (hoveredSkin != 0 && e.type == SDL_MOUSEBUTTONDOWN)
			{
				PlaySound(assets->click);
				selectedSkin = hoveredSkin;
			}
		}

		assets->skinSelector[hoveredSkin != 0 ? hoveredSkin : selectedSkin].Render(0, 0, renderer);
		leaveButton.Render(renderer, assets->closeButton);
		okButton.Render(renderer, assets->okButton);
		Present();
	}
}

Screen App::RunMemories()
{
	const int pages = static_cast<int>(STORY.size());
	int page = std::max(memories - 1, 0);  // open on the latest one

	while (true)
	{
		SDL_Event e;
		while (SDL_PollEvent(&e) != 0)
		{
			if (e.type == SDL_QUIT) return Screen::Quit;
			if (Clicked(leaveButton, e)) return Screen::Menu;
			if (Clicked(nextPageButton, e)) page = std::min(page + 1, pages - 1);
			if (Clicked(backPageButton, e)) page = std::max(page - 1, 0);
		}

		bool recovered = page < memories;
		const Memory lost = {"? ? ?", {"This memory is still missing.", "", "Jump for the golden keys", "to bring it back."}};
		const Memory& memory = recovered ? STORY[page] : lost;

		SDL_SetRenderDrawColor(renderer, 0, 0, 0, 255);
		SDL_RenderClear(renderer);
		SDL_FRect icon = {350, 20, 100, 100};
		assets->key.RenderTo(icon, renderer);
		DrawCentered(assets->memoryTitle, memory.title, assets->font, recovered ? KEY_COLOR : TEXT_COLOR, 130);
		for (size_t i = 0; i < memory.lines.size() && i < MAX_MEMORY_LINES; ++i)
			if (!memory.lines[i].empty())
				DrawCentered(assets->memoryLines[i], memory.lines[i], assets->smallFont, STORY_COLOR, 190.0f + 32 * i);
		DrawCentered(assets->memoryPage, std::to_string(page + 1) + " / " + std::to_string(pages), assets->smallFont, TEXT_COLOR, 460);

		nextPageButton.Render(renderer, assets->continueButton);
		backPageButton.Render(renderer, assets->backPageButton);
		leaveButton.Render(renderer, assets->closeButton);
		Present();
	}
}

Screen App::RunGame()
{
	world.Reset(std::random_device{}() ^ static_cast<unsigned>(SDL_GetPerformanceCounter()));
	highScore = LoadNumber(GamePath(HIGH_SCORE_FILE));
	currentMusic = nullptr;  // restart the song on every run
	PlayMusic(assets->gameMusic);
	newMemories = 0;
	messageSeconds = 0;

	FixedStep step;
	bool paused = false;
	Uint64 lastFrame = SDL_GetPerformanceCounter();

	while (true)
	{
		SDL_Event e;
		while (SDL_PollEvent(&e) != 0)
		{
			if (e.type == SDL_QUIT)
			{
				SaveHighScore();
				return Screen::Quit;
			}
			if (paused && Clicked(pausedMenuButton, e))
			{
				SaveHighScore();
				return Screen::Menu;
			}

			bool pauseKey = e.type == SDL_KEYDOWN && e.key.repeat == 0 &&
			                (e.key.keysym.sym == SDLK_p || e.key.keysym.sym == SDLK_ESCAPE);
			if (Clicked(pauseButton, e) || pauseKey)
			{
				paused = !paused;
				if (paused) Mix_PauseMusic();
				else Mix_ResumeMusic();
			}
			if (!paused && e.type == SDL_KEYDOWN)
			{
				if (e.key.keysym.sym == SDLK_SPACE) world.PressJump();
				if (e.key.keysym.sym == SDLK_m && e.key.repeat == 0) world.PressShoot();
			}
		}

		Uint64 now = SDL_GetPerformanceCounter();
		double elapsed = static_cast<double>(now - lastFrame) / SDL_GetPerformanceFrequency();
		lastFrame = now;
		if (!paused)
		{
			unsigned events = 0;
			for (int ticks = step.Advance(elapsed); ticks > 0; --ticks) events |= world.Tick();
			PlayWorldSounds(events);
			messageSeconds -= elapsed;
			if (events & EVENT_KEY) RecoverMemory();
			if (world.dead)
			{
				SaveHighScore();
				Mix_HaltMusic();
				currentMusic = nullptr;
				return Screen::GameOver;
			}
		}

		DrawWorld(step.Alpha());
		DrawHud();
		if (messageSeconds > 0) DrawCentered(assets->messageText, message, assets->smallFont, KEY_COLOR, 75);
		pauseButton.Render(renderer, paused ? assets->continueButton : assets->pauseButton);
		if (paused) pausedMenuButton.Render(renderer, assets->menuButton);
		Present();
	}
}

Screen App::RunGameOver()
{
	while (true)
	{
		SDL_Event e;
		while (SDL_PollEvent(&e) != 0)
		{
			if (e.type == SDL_QUIT || Clicked(quitButton, e)) return Screen::Quit;
			if (Clicked(againButton, e)) return Screen::Playing;
			if (Clicked(gameOverMenuButton, e)) return Screen::Menu;
		}

		DrawWorld(1);
		DrawHud();
		assets->gameOver.Render(0, 0, renderer);
		againButton.Render(renderer, assets->againButton);
		quitButton.Render(renderer, assets->quitButton);
		gameOverMenuButton.Render(renderer, assets->menuButton);
		if (newMemories > 0)
			DrawCentered(assets->messageText, "New memories: " + std::to_string(newMemories) + ". Read them from the menu.", assets->smallFont, KEY_COLOR, 440);
		Present();
	}
}

void App::SaveHighScore()
{
	if (world.Score() > highScore) SaveNumber(GamePath(HIGH_SCORE_FILE), world.Score());
}

// Saved at once, so that a memory is kept however the run ends.
void App::RecoverMemory()
{
	const int total = static_cast<int>(STORY.size());
	messageSeconds = MESSAGE_SECONDS;
	if (memories == total)
	{
		message = "+" + std::to_string(KEY_POINTS);
		return;
	}
	++memories;
	++newMemories;
	SaveNumber(GamePath(MEMORIES_FILE), memories);
	message = "Memory " + std::to_string(memories) + "/" + std::to_string(total) + " recovered: " + STORY[memories - 1].title;
}

void App::PlayMusic(Mix_Music* music)
{
	if (music == currentMusic) return;
	Mix_PlayMusic(music, LOOP_FOREVER);
	currentMusic = music;
}

void App::PlaySound(Mix_Chunk* sound)
{
	Mix_PlayChannel(ANY_CHANNEL, sound, NO_LOOP);
}

void App::PlayWorldSounds(unsigned events)
{
	if (events & EVENT_JUMP) PlaySound(assets->jump);
	if (events & EVENT_SHOOT) PlaySound(assets->shoot);
	if (events & (EVENT_PICKUP | EVENT_KEY)) PlaySound(assets->buff);
	if (events & (EVENT_HURT | EVENT_DEATH)) PlaySound(assets->lose);
}

bool App::Clicked(Button& button, const SDL_Event& e)
{
	if (!button.HandleEvent(e)) return false;
	PlaySound(assets->click);
	return true;
}

void App::SetVolumeSlider(int x)
{
	volumeSliderX = std::max(SLIDER_START_X, std::min(x, SLIDER_END_X));
	volume = (volumeSliderX - SLIDER_START_X) * MIX_MAX_VOLUME / (SLIDER_END_X - SLIDER_START_X);
	Mix_VolumeMusic(volume);
	Mix_Volume(ANY_CHANNEL, volume);
}

// Draws the world between its previous tick (alpha 0) and its current one (alpha 1), so
// that movement stays smooth on displays faster than TICKS_PER_SECOND.
void App::DrawWorld(float alpha)
{
	float behind = (1 - alpha) * world.speed;

	for (int i = 0; i < BACKGROUND_LAYER; ++i)
	{
		const LTexture& layer = assets->background[i];
		int offset = static_cast<int>(std::fmod((world.distance - behind) * LAYER_SPEED[i], layer.GetWidth()));
		layer.Render(static_cast<float>(-offset), 0, renderer);
		layer.Render(static_cast<float>(layer.GetWidth() - offset), 0, renderer);
	}
	assets->backgroundShade.Render(0, 0, renderer);

	for (const Platform& platform : world.platforms)
	{
		SDL_Rect clip = {0, 0, std::min(static_cast<int>(platform.w), assets->ground.GetWidth()), assets->ground.GetHeight()};
		assets->ground.RenderTo({platform.x + behind, platform.y, platform.w, GROUND_SPRITE_HEIGHT}, renderer, &clip);
	}

	for (const Obstacle& obstacle : world.obstacles)
	{
		// The sprites are larger than the boxes that hurt.
		bool isRobot = obstacle.type == ObstacleType::Robot;
		float left = obstacle.box.x + behind - (isRobot ? 10 : 15);
		float top = obstacle.box.y - (isRobot ? 20 : 10);
		(isRobot ? assets->robot : assets->poison).RenderTo({left, top, OBSTACLE_SPRITE_SIZE, OBSTACLE_SPRITE_SIZE}, renderer);
	}

	for (const Box& powerUp : world.powerUps)
		assets->powerUp.RenderTo({powerUp.x + behind, powerUp.y, powerUp.w, powerUp.h}, renderer);

	for (const Box& key : world.keys)
		assets->key.RenderTo({key.x + behind - 10, key.y - 10, key.w + 20, key.h + 20}, renderer);

	int skin = std::max(selectedSkin, 1) - 1;
	for (const Bullet& bullet : world.bullets)
		assets->bullet[skin].Render(bullet.box.x - (1 - alpha) * BULLET_SPEED, bullet.box.y, renderer);

	bool blinkedOff = !world.dead && world.invincibleTicks / BLINK_TICKS % 2 == 1;
	if (!blinkedOff)
	{
		float y = world.previousPlayerY + (world.player.y - world.previousPlayerY) * alpha;
		int frame = static_cast<int>(world.distance / PIXELS_PER_RUNNING_FRAME) % RUNNING_FRAMES;
		SDL_Rect clip = Frame(assets->character[skin], frame, RUNNING_FRAMES);
		assets->character[skin].RenderTo({world.player.x - 31, y - 23, PLAYER_SPRITE_SIZE, PLAYER_SPRITE_SIZE}, renderer, &clip);
	}

	int flash = world.invincibleTicks - (INVINCIBLE_TICKS - HURT_FLASH_TICKS);
	if (flash > 0 && !world.dead)
	{
		SDL_SetRenderDrawColor(renderer, 255, 40, 90, static_cast<Uint8>(HURT_FLASH_ALPHA * flash / HURT_FLASH_TICKS));
		SDL_RenderFillRect(renderer, nullptr);
	}
}

void App::DrawHud()
{
	SDL_Rect hearts = Frame(assets->heart, world.hearts, MAX_HEARTS + 1);
	assets->heart.Render(REMAINING_HEARTS_POSX, REMAINING_HEARTS_POSY, renderer, &hearts);

	assets->bullet[std::max(selectedSkin, 1) - 1].Render(BULLET_POSX, BULLET_POSY, renderer);
	assets->ammoText.LoadFromRenderedText(std::to_string(world.ammo), assets->font, TEXT_COLOR, renderer);
	assets->ammoText.Render(BULLET_COUNT_POSX, HUD_TEXT_POSY, renderer);

	assets->key.RenderTo({KEY_ICON_POSX, KEY_ICON_POSY, KEY_ICON_SIZE, KEY_ICON_SIZE}, renderer);
	assets->keyText.LoadFromRenderedText(std::to_string(memories) + "/" + std::to_string(STORY.size()), assets->font, TEXT_COLOR, renderer);
	assets->keyText.Render(BULLET_COUNT_POSX, KEY_COUNT_POSY, renderer);

	assets->highScoreText.LoadFromRenderedText("/" + std::to_string(highScore), assets->font, TEXT_COLOR, renderer);
	assets->scoreText.LoadFromRenderedText(std::to_string(world.Score()), assets->font, TEXT_COLOR, renderer);
	int highScoreX = HIGH_SCORE_RIGHT - assets->highScoreText.GetWidth();
	int scoreX = highScoreX - SCORE_SPACING - assets->scoreText.GetWidth();
	assets->highScoreText.Render(static_cast<float>(highScoreX), HUD_TEXT_POSY, renderer);
	assets->scoreText.Render(static_cast<float>(scoreX), HUD_TEXT_POSY, renderer);
}

void App::DrawCentered(LTexture& texture, const std::string& text, TTF_Font* font, SDL_Color color, float y)
{
	texture.LoadFromRenderedText(text, font, color, renderer);
	texture.Render(static_cast<float>((SCREEN_WIDTH - texture.GetWidth()) / 2), y, renderer);
}

void App::Present()
{
	SDL_RenderPresent(renderer);
	if (!hasVsync) SDL_Delay(5);
}
