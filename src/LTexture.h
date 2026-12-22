#ifndef LTEXTURE_H_
#define LTEXTURE_H_

#include "Game_Base.h"

// Owns one SDL_Texture and destroys it when freed. It cannot be copied, because two
// copies would destroy the same texture twice: pass it by reference.
class LTexture
{
public:
	LTexture() = default;
	~LTexture();

	LTexture(const LTexture&) = delete;
	LTexture& operator=(const LTexture&) = delete;

	void Free();

	bool LoadFromFile(const std::string& path, SDL_Renderer* renderer);

	// Does nothing when the text has not changed since the last call.
	bool LoadFromRenderedText(const std::string& text, TTF_Font* font, SDL_Color color, SDL_Renderer* renderer);

	void Render(float x, float y, SDL_Renderer* renderer, const SDL_Rect* clip = nullptr) const;

	void RenderTo(const SDL_FRect& area, SDL_Renderer* renderer, const SDL_Rect* clip = nullptr) const;

	int GetWidth() const { return mWidth; }
	int GetHeight() const { return mHeight; }

private:
	bool CreateFromSurface(SDL_Surface* surface, SDL_Renderer* renderer);

	SDL_Texture* mTexture = nullptr;
	int mWidth = 0;
	int mHeight = 0;
	std::string mText;
};

#endif
