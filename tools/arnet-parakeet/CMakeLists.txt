# arnet-parakeet (B373): klein hulpprogramma dat Parakeet geladen houdt. Alleen c-api.h van Sherpa-ONNX v2.0.3
# is nodig bij het bouwen; de bibliotheek zelf laadt het programma pas tijdens gebruik.
cmake_minimum_required(VERSION 3.16)
project(arnet_parakeet C)
add_executable(arnet-parakeet arnet-parakeet.c)
if(MSVC)
  set_property(TARGET arnet-parakeet PROPERTY MSVC_RUNTIME_LIBRARY "MultiThreaded")
  target_compile_options(arnet-parakeet PRIVATE /W3)
else()
  target_compile_options(arnet-parakeet PRIVATE -O2 -Wall)
  target_link_libraries(arnet-parakeet PRIVATE ${CMAKE_DL_LIBS})
endif()
