#include <SDL2/SDL.h>

#include "App.h"

// SDL needs this exact signature on Windows.
int main(int /*argc*/, char* /*argv*/[])
{
	App app;
	if (!app.Init()) return 1;
	app.Run();
	return 0;
}
