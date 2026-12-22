#include "LTexture.h"

LTexture::~LTexture()
{
	Free();
}

void LTexture::Free()
{
	if (mTexture != nullptr) SDL_DestroyTexture(mTexture);
	mTexture = nullptr;
	mWidth = 0;
	mHeight = 0;
	mText.clear();
}

bool LTexture::CreateFromSurface(SDL_Surface* surface, SDL_Renderer* renderer)
{
	mTexture = SDL_CreateTextureFromSurface(renderer, surface);
	if (mTexture == nullptr)
	{
		LogError("Can not create texture from surface");
	}
	else
	{
		mWidth = surface->w;
		mHeight = surface->h;
	}
	SDL_FreeSurface(surface);
	return mTexture != nullptr;
}

bool LTexture::LoadFromFile(const std::string& path, SDL_Renderer* renderer)
{
	Free();

	SDL_Surface* surface = IMG_Load(path.c_str());
	if (surface == nullptr)
	{
		LogError("Can not load image " + path, IMG_ERROR);
		return false;
	}
	SDL_SetColorKey(surface, SDL_TRUE, SDL_MapRGB(surface->format, 0, 255, 255));
	return CreateFromSurface(surface, renderer);
}

bool LTexture::LoadFromRenderedText(const std::string& text, TTF_Font* font, SDL_Color color, SDL_Renderer* renderer)
{
	if (mTexture != nullptr && text == mText) return true;
	Free();

	SDL_Surface* surface = TTF_RenderText_Solid(font, text.c_str(), color);
	if (surface == nullptr)
	{
		LogError("Can not render text", TTF_ERROR);
		return false;
	}
	mText = text;
	return CreateFromSurface(surface, renderer);
}

void LTexture::Render(float x, float y, SDL_Renderer* renderer, const SDL_Rect* clip) const
{
	float width = static_cast<float>(clip != nullptr ? clip->w : mWidth);
	float height = static_cast<float>(clip != nullptr ? clip->h : mHeight);
	RenderTo({x, y, width, height}, renderer, clip);
}

void LTexture::RenderTo(const SDL_FRect& area, SDL_Renderer* renderer, const SDL_Rect* clip) const
{
	SDL_RenderCopyF(renderer, mTexture, clip, &area);
}
