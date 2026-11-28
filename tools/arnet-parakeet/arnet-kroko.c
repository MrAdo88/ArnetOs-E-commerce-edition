/*
 * arnet-kroko (B375, spraakplan fase 4b): meeschrijven met het streamingmodel Kroko-ASR NL (Banafo, CC-BY-SA).
 * Zelfde opzet als arnet-parakeet: laadt de C-bibliotheek van Sherpa-ONNX v2.0.3 tijdens gebruik, houdt het model
 * geladen en praat via stdin/stdout (geen netwerk). De tussentekst is alleen voor op het scherm; de eindtekst maakt
 * ARNET met Parakeet of Whisper.
 *
 * Starten:  arnet-kroko <c-api-bibliotheek> <encoder> <decoder> <joiner> <tokens> <threads>
 * Antwoord: "KLAAR" of "FOUT\t<reden>" (en stoppen).
 * Vragen:   "BEGIN"                      → nieuwe opname; antwoord "OK"
 *           "AUDIO\t<base64 van 16 kHz mono 16-bit samples>" → antwoord "TEKST\t<tussentekst tot nu toe>"
 *           "EINDE"                      → opname klaar; antwoord "TEKST\t<laatste tekst>"
 *           "STOP"                       → opname weggooien zonder nog te rekenen; antwoord "OK"
 * Na EINDE of STOP eerst weer BEGIN. Een te lange regel wordt helemaal weggegooid (antwoord FOUT).
 * Einde van stdin: stoppen.
 */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "c-api.h"

#ifdef _WIN32
#include <fcntl.h>
#include <io.h>
#include <windows.h>
typedef HMODULE lib_t;
static wchar_t *wide(const char *s) {
  int n = MultiByteToWideChar(CP_UTF8, 0, s, -1, NULL, 0);
  wchar_t *w = (wchar_t *)malloc(sizeof(wchar_t) * (n > 0 ? n : 1));
  if (!w) return NULL;
  if (n <= 0 || !MultiByteToWideChar(CP_UTF8, 0, s, -1, w, n)) w[0] = 0;
  return w;
}
static char *utf8(const wchar_t *w) {
  int n = WideCharToMultiByte(CP_UTF8, 0, w, -1, NULL, 0, NULL, NULL);
  char *s = (char *)malloc(n > 0 ? n : 1);
  if (!s) return NULL;
  if (n <= 0 || !WideCharToMultiByte(CP_UTF8, 0, w, -1, s, n, NULL, NULL)) s[0] = 0;
  return s;
}
static lib_t open_lib(const char *path) {
  wchar_t *w = wide(path);
  if (!w) return NULL;
  lib_t h = LoadLibraryExW(w, NULL, LOAD_WITH_ALTERED_SEARCH_PATH);
  free(w);
  return h;
}
static void *sym(lib_t h, const char *name) { return (void *)GetProcAddress(h, name); }
#else
#include <dlfcn.h>
typedef void *lib_t;
static lib_t open_lib(const char *path) { return dlopen(path, RTLD_NOW | RTLD_LOCAL); }
static void *sym(lib_t h, const char *name) { return dlsym(h, name); }
#endif

typedef const SherpaOnnxOnlineRecognizer *(*create_rec_t)(const SherpaOnnxOnlineRecognizerConfig *);
typedef const SherpaOnnxOnlineStream *(*create_stream_t)(const SherpaOnnxOnlineRecognizer *);
typedef void (*accept_t)(const SherpaOnnxOnlineStream *, int32_t, const float *, int32_t);
typedef int32_t (*ready_t)(const SherpaOnnxOnlineRecognizer *, const SherpaOnnxOnlineStream *);
typedef void (*decode_t)(const SherpaOnnxOnlineRecognizer *, const SherpaOnnxOnlineStream *);
typedef const SherpaOnnxOnlineRecognizerResult *(*result_t)(const SherpaOnnxOnlineRecognizer *, const SherpaOnnxOnlineStream *);
typedef void (*free_result_t)(const SherpaOnnxOnlineRecognizerResult *);
typedef void (*finished_t)(const SherpaOnnxOnlineStream *);
typedef void (*free_stream_t)(const SherpaOnnxOnlineStream *);

static void reply(const char *kind, const char *text) {
  fputs(kind, stdout);
  if (text) {
    fputc('\t', stdout);
    for (const char *p = text; *p; ++p) fputc((*p == '\n' || *p == '\r' || *p == '\t') ? ' ' : *p, stdout);
  }
  fputc('\n', stdout);
  fflush(stdout);
}

/* Base64 → bytes; geeft het aantal bytes terug, of -1 bij ongeldige invoer. */
static long unbase64(const char *in, unsigned char *out) {
  static signed char t[256];
  static int init = 0;
  if (!init) {
    memset(t, -1, sizeof(t));
    const char *a = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    for (int i = 0; i < 64; ++i) t[(unsigned char)a[i]] = (signed char)i;
    init = 1;
  }
  long n = 0;
  int bits = 0;
  unsigned int acc = 0;
  for (const unsigned char *p = (const unsigned char *)in; *p; ++p) {
    if (*p == '=') break;
    if (t[*p] < 0) return -1;
    acc = (acc << 6) | (unsigned int)t[*p];
    bits += 6;
    if (bits >= 8) {
      bits -= 8;
      out[n++] = (unsigned char)((acc >> bits) & 0xFF);
    }
  }
  return n;
}

static int run(int argc, char **argv) {
  if (argc != 7) {
    reply("FOUT", "gebruik: arnet-kroko <bibliotheek> <encoder> <decoder> <joiner> <tokens> <threads>");
    return 2;
  }
  lib_t lib = open_lib(argv[1]);
  if (!lib) {
    reply("FOUT", "de Sherpa-ONNX-bibliotheek kon niet geladen worden");
    return 1;
  }
  create_rec_t create_rec = (create_rec_t)sym(lib, "SherpaOnnxCreateOnlineRecognizer");
  create_stream_t create_stream = (create_stream_t)sym(lib, "SherpaOnnxCreateOnlineStream");
  accept_t accept = (accept_t)sym(lib, "SherpaOnnxOnlineStreamAcceptWaveform");
  ready_t ready = (ready_t)sym(lib, "SherpaOnnxIsOnlineStreamReady");
  decode_t decode = (decode_t)sym(lib, "SherpaOnnxDecodeOnlineStream");
  result_t result = (result_t)sym(lib, "SherpaOnnxGetOnlineStreamResult");
  free_result_t free_result = (free_result_t)sym(lib, "SherpaOnnxDestroyOnlineRecognizerResult");
  finished_t finished = (finished_t)sym(lib, "SherpaOnnxOnlineStreamInputFinished");
  free_stream_t free_stream = (free_stream_t)sym(lib, "SherpaOnnxDestroyOnlineStream");
  if (!create_rec || !create_stream || !accept || !ready || !decode || !result || !free_result || !finished || !free_stream) {
    reply("FOUT", "de Sherpa-ONNX-bibliotheek mist functies (andere versie?)");
    return 1;
  }
  SherpaOnnxOnlineRecognizerConfig config;
  memset(&config, 0, sizeof(config));
  config.feat_config.sample_rate = 16000;
  config.feat_config.feature_dim = 80;
  config.model_config.transducer.encoder = argv[2];
  config.model_config.transducer.decoder = argv[3];
  config.model_config.transducer.joiner = argv[4];
  config.model_config.tokens = argv[5];
  config.model_config.num_threads = atoi(argv[6]) > 0 ? atoi(argv[6]) : 1;
  config.model_config.provider = "cpu";
  config.decoding_method = "greedy_search";
  const SherpaOnnxOnlineRecognizer *rec = create_rec(&config);
  if (!rec) {
    reply("FOUT", "het model kon niet geladen worden");
    return 1;
  }
  reply("KLAAR", NULL);
  static char line[1 << 22];                /* ±4 MB: ruim 2 minuten audio als base64 */
  static unsigned char raw[3 << 20];        /* ±3 MB */
  static float samples[(3 << 20) / 2];
  const SherpaOnnxOnlineStream *s = NULL;
  int ended = 1; /* geen open opname: eerst BEGIN */
  while (fgets(line, sizeof(line), stdin)) {
    size_t len = strlen(line);
    if (len && line[len - 1] != '\n' && !feof(stdin)) {
      /* Te lang voor de buffer: de rest van deze regel weggooien, anders wordt die als nieuwe vraag gelezen. */
      int c;
      while ((c = fgetc(stdin)) != EOF && c != '\n') {
      }
      reply("FOUT", "regel te lang");
      continue;
    }
    while (len && (line[len - 1] == '\n' || line[len - 1] == '\r')) line[--len] = 0;
    if (strcmp(line, "BEGIN") == 0) {
      if (s) free_stream(s);
      s = create_stream(rec);
      ended = s ? 0 : 1;
      reply(s ? "OK" : "FOUT", s ? NULL : "kon geen opname starten");
      continue;
    }
    if (strcmp(line, "STOP") == 0) {
      if (s) free_stream(s);
      s = NULL;
      ended = 1;
      reply("OK", NULL);
      continue;
    }
    if (!s || ended) {
      reply("FOUT", "eerst BEGIN");
      continue;
    }
    if (strncmp(line, "AUDIO\t", 6) == 0) {
      long n = unbase64(line + 6, raw);
      if (n < 0) {
        reply("FOUT", "ongeldige audio");
        continue;
      }
      int32_t k = (int32_t)(n / 2);
      for (int32_t i = 0; i < k; ++i) samples[i] = (int16_t)(raw[2 * i] | (raw[2 * i + 1] << 8)) / 32768.0f;
      accept(s, 16000, samples, k);
    } else if (strcmp(line, "EINDE") == 0) {
      /* 0,8 s stilte erachter, zodat het laatste woord af is (zoals gemeten). */
      static float zeros[12800];
      accept(s, 16000, zeros, 12800);
      finished(s);
      ended = 1;
    } else {
      reply("FOUT", "onbekende vraag");
      continue;
    }
    while (ready(rec, s)) decode(rec, s);
    const SherpaOnnxOnlineRecognizerResult *r = result(rec, s);
    reply("TEKST", r && r->text ? r->text : "");
    if (r) free_result(r);
  }
  if (s) free_stream(s);
  return 0;
}

#ifdef _WIN32
int wmain(int argc, wchar_t **wargv) {
  char **argv = (char **)calloc((size_t)argc + 1, sizeof(char *));
  if (!argv) return 1;
  for (int i = 0; i < argc; ++i) argv[i] = utf8(wargv[i]);
  _setmode(_fileno(stdout), _O_BINARY);
  return run(argc, argv);
}
#else
int main(int argc, char **argv) { return run(argc, argv); }
#endif
