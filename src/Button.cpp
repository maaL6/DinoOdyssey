#include "Button.h"

Button::Button(int x, int y, SDL_Rect interactArea, ButtonSheet buttonSheet)
	: position{x, y}, interact{x + interactArea.x, y + interactArea.y, interactArea.w, interactArea.h}, sheet(buttonSheet)
{
}

bool Button::HandleEvent(const SDL_Event& e)
{
	SDL_Point mouse;
	if (e.type == SDL_MOUSEMOTION) mouse = {e.motion.x, e.motion.y};
	else if (e.type == SDL_MOUSEBUTTONDOWN) mouse = {e.button.x, e.button.y};
	else return false;

	hovered = SDL_PointInRect(&mouse, &interact);
	return hovered && e.type == SDL_MOUSEBUTTONDOWN && e.button.button == SDL_BUTTON_LEFT;
}

void Button::Render(SDL_Renderer* renderer, const LTexture& texture) const
{
	int width = texture.GetWidth() / 2;
	bool secondSprite = hovered == (sheet == ButtonSheet::NormalFirst);
	SDL_Rect clip = {secondSprite ? width : 0, 0, width, texture.GetHeight()};
	texture.Render(static_cast<float>(position.x), static_cast<float>(position.y), renderer, &clip);
}
