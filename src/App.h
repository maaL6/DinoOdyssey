#ifndef APP_H_
#define APP_H_

#include <memory>

#include "Assets.h"
#include "Button.h"
#include "World.h"

enum class Screen { Menu, Help, SkinSelector, Memories, Playing, GameOver, Quit };

// The window and its screens. Each Run... function shows one screen until the player
// leaves it, and returns the screen to show next.
class App
{
public:
	App() = default;
	~App();

	App(const App&) = delete;
	App& operator=(const App&) = delete;

	bool Init();
	void Run();

private:
	Screen RunMenu();
	Screen RunHelp();
	Screen RunSkinSelector();
	Screen RunMemories();
	Screen RunGame();
	Screen RunGameOver();

	void EnterScreen();
	void SaveHighScore();
	void RecoverMemory();

	void PlayMusic(Mix_Music* music);
	void PlaySound(Mix_Chunk* sound);
	void PlayWorldSounds(unsigned events);
	bool Clicked(Button& button, const SDL_Event& e);
	void SetVolumeSlider(int x);

	void DrawWorld(float alpha);
	void DrawHud();
	void DrawCentered(LTexture& texture, const std::string& text, TTF_Font* font, SDL_Color color, float y);
	void Present();

	SDL_Window* window = nullptr;
	SDL_Renderer* renderer = nullptr;
	bool hasVsync = false;
	std::unique_ptr<Assets> assets;
	Mix_Music* currentMusic = nullptr;

	World world{0};
	int highScore = 0;
	int memories = 0;          // recovered so far, over all runs
	int newMemories = 0;       // recovered during the current run
	std::string message;       // shown for a moment during the game
	double messageSeconds = 0;
	int selectedSkin = 0;  // 0: nothing selected, play with the first one
	int volumeSliderX = (SLIDER_START_X + SLIDER_END_X) / 2;
	int volume = 0;

	Button playButton{420, 230, {29, 23, 120, 40}};
	Button helpButton{420, 300, {29, 23, 120, 40}};
	Button closeButton{740, 0, {15, 15, 30, 30}};
	Button settingButton{740, 45, {15, 15, 30, 30}};
	Button memoriesButton{740, 90, {15, 15, 30, 30}};
	Button soundButton{0, 435, {15, 18, 29, 24}};

	Button leaveButton{2, 3, {15, 15, 30, 30}};
	Button backPageButton{693, 440, {20, 19, 23, 22}, ButtonSheet::HoverFirst};
	Button nextPageButton{740, 440, {20, 19, 23, 22}};
	Button okButton{310, 370, {29, 23, 120, 40}};

	Button pauseButton{744, 0, {15, 15, 30, 30}};
	// Not over a button of the main menu, or a double click would press that one too.
	Button pausedMenuButton{370, 220, {15, 15, 30, 30}};

	Button againButton{200, 300, {30, 25, 120, 40}};
	Button quitButton{420, 300, {29, 23, 120, 40}};
	Button gameOverMenuButton{370, 370, {15, 15, 30, 30}};
};

#endif
