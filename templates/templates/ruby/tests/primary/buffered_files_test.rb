# frozen_string_literal: true
# typed: true

require_relative "../lib/openapi"
require_relative "common_helper_test"
require "minitest/autorun"

module OpenApiSDK
  class TestBufferedFiles < Minitest::Test
    def setup
      @sdk = OpenApiSDK::SDK.new(server_url: CommonHelpers.httpbin_url)
      @data = File.binread("test/testdata/testUpload.json")
    end

    def test_put_bytes
      res = @sdk.request_bodies.request_body_put_bytes(request: @data)
      assert_equal(200, res.http_meta.response.status)
      assert_equal(@data, res.res.data)
      record_test("request-bodies-put-bytes")
    end

    def test_put_bytes_with_params
      res = @sdk.request_bodies.request_body_put_bytes_with_params(request_body: @data, query_string_param: "test param")
      assert_equal(200, res.http_meta.response.status)
      assert_equal(@data, res.res.data)
      assert_equal("test param", res.res.args.query_string_param)
      record_test("request-bodies-put-bytes-with-params")
    end

    def test_put_multipart_file
      file = Models::Operations::RequestBodyPutMultipartFileFile.new(content: @data, file_name: "testUpload.json")
      req = Models::Operations::RequestBodyPutMultipartFileRequestBody.new(file: file)
      res = @sdk.request_bodies.request_body_put_multipart_file(request: req)

      assert_equal(200, res.http_meta.response.status)
      assert_equal({ "file" => @data }, res.res.files)
      record_test("request-bodies-put-multipart-file")
    end

    def test_put_multipart_file_ref
      file = Models::Shared::BinaryString.new(content: @data, file_name: "testUpload.json")
      req = Models::Operations::RequestBodyPutMultipartFileRefRequestBody.new(file: file)
      res = @sdk.request_bodies.request_body_put_multipart_file_ref(request: req)

      assert_equal(200, res.http_meta.response.status)
      assert_equal({ "file" => @data }, res.res.files)
      record_test("request-bodies-put-multipart-file-ref")
    end

    def test_get_bytes
      res = @sdk.response_bodies.response_body_bytes_get(seed: 123)

      assert_equal(200, res.http_meta.response.status)
      assert_equal(File.binread(".speakeasy/testfiles/testBytes.bin"), res.bytes.b)
      record_test("response-bodies-bytes-get")
    end
  end
end
