#pragma once

#if defined(_WIN32) && defined(MIZUKI_DLL)
#define MIZUKI_API __declspec(dllexport)
#else
#define MIZUKI_API
#endif

extern "C" MIZUKI_API void mizuki_start();
extern "C" MIZUKI_API void mizuki_screen_resolution_start();

#undef MIZUKI_API
