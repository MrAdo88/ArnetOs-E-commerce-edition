# arnet-parakeet (B373): klein hulpprogramma dat Parakeet geladen houdt. Alleen c-api.h van Sherpa-ONNX v2.0.3
# is nodig bij het bouwen; de bibliotheek zelf laadt het programma pas tijdens gebruik.
cmake_minimum_required(VERSION 3.16)
project(arnet_parakeet C)
# arnet-kroko (B375): meeschrijven met Kroko-ASR NL, zelfde opzet. Elk programma is een eigen doel, zodat build.sh
# ze los kan bouwen (een fout in het ene houdt het andere niet tegen). arnet-vad (B377): onderbreken met je stem.
foreach(prog arnet-parakeet arnet-kroko arnet-vad)
  add_executable(${prog} ${prog}.c)
  if(MSVC)
    set_property(TARGET ${prog} PROPERTY MSVC_RUNTIME_LIBRARY "MultiThreaded")
    target_compile_options(${prog} PRIVATE /W3)
  else()
    target_compile_options(${prog} PRIVATE -O2 -Wall)
    target_link_libraries(${prog} PRIVATE ${CMAKE_DL_LIBS})
  endif()
endforeach()
