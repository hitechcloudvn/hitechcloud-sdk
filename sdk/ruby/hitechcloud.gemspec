# frozen_string_literal: true

require_relative 'lib/hitechcloud/version'

Gem::Specification.new do |spec|
  spec.name = 'hitechcloud'
  spec.version = HiTechCloud::VERSION
  spec.authors = ['HiTechCloud Vietnam']
  spec.email = ['support@hitechcloud.vn']

  spec.summary = 'Official Ruby SDK for the HiTechCloud User API'
  spec.description = 'Official Ruby SDK for HiTechCloud hosting platform API. Manage domains, services, DNS, SSL, billing, and more.'
  spec.homepage = 'https://developers.hitechcloud.vn/sdk'
  spec.metadata['source_code_uri'] = 'https://github.com/hitechcloudvn/hitechcloud-sdk'
  spec.license = 'MIT'
  spec.required_ruby_version = '>= 3.0'

  spec.files = Dir['lib/**/*.rb', 'README.md', 'LICENSE']
  spec.require_paths = ['lib']

  spec.add_dependency 'net-http'
  spec.add_dependency 'json'
end
