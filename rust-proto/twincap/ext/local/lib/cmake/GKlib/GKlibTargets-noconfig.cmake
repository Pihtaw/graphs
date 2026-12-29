#----------------------------------------------------------------
# Generated CMake target import file.
#----------------------------------------------------------------

# Commands may need to know the format version.
set(CMAKE_IMPORT_FILE_VERSION 1)

# Import target "GKlib::GKlib" for configuration ""
set_property(TARGET GKlib::GKlib APPEND PROPERTY IMPORTED_CONFIGURATIONS NOCONFIG)
set_target_properties(GKlib::GKlib PROPERTIES
  IMPORTED_LINK_INTERFACE_LANGUAGES_NOCONFIG "C"
  IMPORTED_LOCATION_NOCONFIG "${_IMPORT_PREFIX}/lib/libGKlib.a"
  )

list(APPEND _cmake_import_check_targets GKlib::GKlib )
list(APPEND _cmake_import_check_files_for_GKlib::GKlib "${_IMPORT_PREFIX}/lib/libGKlib.a" )

# Commands beyond this point should not need to know the version.
set(CMAKE_IMPORT_FILE_VERSION)
