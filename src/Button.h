#ifndef BUTTON_H_
#define BUTTON_H_

#include "LTexture.h"

// Position of the two sprites inside a button image.
enum class ButtonSheet { NormalFirst, HoverFirst };

class Button
{
public:
	// `interact` is the clickable area, relative to the top left corner of the sprite.
	Button(int x, int y, SDL_Rect interact, ButtonSheet sheet = ButtonSheet::NormalFirst);

	// Follows the mouse and returns true when the button is clicked.
	bool HandleEvent(const SDL_Event& e);

	void Render(SDL_Renderer* renderer, const LTexture& texture) const;

private:
	SDL_Point position;
	SDL_Rect interact;
	ButtonSheet sheet;
	bool hovered = false;
};

#endif
