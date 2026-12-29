Pod::Spec.new do |s|
  s.name           = 'VivariumDevice'
  s.version        = '1.0.0'
  s.summary        = 'What Vivarium asks of the device with what iOS brings: the text of a PDF, and an interview recorded and written here.'
  s.license        = 'Apache-2.0'
  s.author         = 'Vivarium'
  s.homepage       = 'https://github.com/MarsGotta/vivarium'
  s.platforms      = { :ios => '16.4' }
  s.swift_version  = '5.9'
  s.source         = { git: 'https://github.com/MarsGotta/vivarium.git' }
  s.static_framework = true

  s.dependency 'ExpoModulesCore'

  s.source_files = '**/*.swift'
end
