import { configure } from "@testing-library/react";

// Op een drukke computer laadt een pagina soms pas na meer dan 1 seconde (de standaard van
// Testing Library). Dan faalde findBy*/waitFor terwijl de app het goed deed. Een echte fout faalt
// nog steeds, alleen iets later.
configure({ asyncUtilTimeout: 5000 });
