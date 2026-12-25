#!/usr/bin/env python3
"""Stampa la versione del contesto OpenGL ES che EGL dà senza schermo: scripts/gles30.sh ci prova che la simulazione regge."""
import ctypes as c

egl, gl = c.CDLL("libEGL.so.1"), c.CDLL("libGLESv2.so.2")
egl.eglGetPlatformDisplay.restype = c.c_void_p
egl.eglGetPlatformDisplay.argtypes = [c.c_uint, c.c_void_p, c.c_void_p]
for f in ("eglInitialize", "eglChooseConfig", "eglCreateContext", "eglMakeCurrent"):
    getattr(egl, f).argtypes = [c.c_void_p] * {"eglInitialize": 3, "eglChooseConfig": 5, "eglCreateContext": 4, "eglMakeCurrent": 4}[f]
egl.eglCreateContext.restype = c.c_void_p
gl.glGetString.restype = c.c_char_p
dpy = egl.eglGetPlatformDisplay(0x31DD, None, None)  # EGL_PLATFORM_SURFACELESS_MESA
if not egl.eglInitialize(dpy, None, None):
    raise SystemExit("EGL senza schermo non disponibile")
egl.eglBindAPI(0x30A0)  # EGL_OPENGL_ES_API
cfg, n = c.c_void_p(), c.c_int()
egl.eglChooseConfig(dpy, (c.c_int * 5)(0x3040, 0x40, 0x3033, 0, 0x3038), c.byref(cfg), 1, c.byref(n))
ctx = egl.eglCreateContext(dpy, cfg, None, (c.c_int * 3)(0x3098, 3, 0x3038))
if not ctx or not egl.eglMakeCurrent(dpy, None, None, ctx):
    raise SystemExit("contesto GLES 3 non creato")
print(gl.glGetString(0x1F02).decode())
