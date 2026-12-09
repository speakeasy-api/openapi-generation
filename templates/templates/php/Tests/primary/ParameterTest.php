declare(strict_types=1);

namespace OpenAPI\OpenAPI\Tests;

use OpenAPI\OpenAPI\Models\Operations\OptionalNullableSpecialHeadersRequest;
use OpenAPI\OpenAPI\Models\Shared\DeepObjectQueryParams;
use OpenAPI\OpenAPI\Models\Shared\DeepObjectQueryParams2;
use OpenAPI\OpenAPI\Models\Shared\HeaderEnum;
use OpenAPI\OpenAPI\Models\Shared\HeaderIntEnum;
use OpenAPI\OpenAPI\Tests\CommonHelpers;
use OpenAPI\OpenAPI\Tests\Helpers\Helpers;
use OpenAPI\OpenAPI\Utils\JSON;
use GuzzleHttp\Client;
use GuzzleHttp\Handler\MockHandler;
use GuzzleHttp\Psr7\Response;
use OpenAPI\OpenAPI\SDK;
use PHPUnit\Framework\Attributes\TestWith;
use PHPUnit\Framework\TestCase;

final class ParameterTest extends TestCase
{
    #[TestWith(['Header', 'Operation', 'test1'])]
    #[TestWith(['Header', 'Path', true])]
    #[TestWith(['Path', 'Operation', 'test'])]
    #[TestWith(['Path', 'Path', true])]
    #[TestWith(['Query', 'Operation', 'test1'])]
    #[TestWith(['Query', 'Path', false])]
    public function testDuplicateParameter(string $location, string $level, string|bool $value): void
    {
        $objectResponse = $location === 'Path' && $level === 'Operation';
        $mock = new MockHandler([new Response(
            200,
            ['Content-Type' => 'application/json'],
            $objectResponse ? '{"json":"test"}' : '"test"'
        )]);
        $sdk = SDK::builder()->setClient(new Client(['handler' => $mock]))->build();
        $operation = 'duplicate'.$location.'ParameterAt'.$level.'LevelDoesNotError';
        $response = $sdk->parameters->$operation($value);

        $request = $mock->getLastRequest();
        $expected = is_bool($value) ? json_encode($value) : $value;
        switch ($location) {
            case 'Header':
                $this->assertSame([$expected], $request->getHeader('param'));
                break;
            case 'Path':
                $this->assertSame($expected, basename($request->getUri()->getPath()));
                $this->assertSame(1, substr_count($request->getUri()->getPath(), '/'.$expected));
                break;
            case 'Query':
                $this->assertSame('param='.$expected, $request->getUri()->getQuery());
                break;
        }
        $this->assertSame('test', $objectResponse ? $response->object->json : $response->string);
        CommonHelpers::recordTest('duplicate-'.strtolower($location).'-parameter-at-'.strtolower($level).'-level-does-not-error');
    }

    public function testMixedParametersPrimitives(): void
    {
        CommonHelpers::recordTest('parameters-mixed-primitives');

        $sdk = \OpenAPI\OpenAPI\SDK::builder()->setServerUrl(Helpers::getHttpBinUrl())->build();

        $this->assertInstanceOf(\OpenAPI\OpenAPI\SDK::class, $sdk);

        $response = $sdk->parameters->mixedParametersPrimitives('headerValue', 'pathValue', 'queryValue');

        $this->assertNotNull($response);
        $this->assertEquals(200, $response->httpMeta->response->getStatusCode());
        $this->assertNotNull($response->res);
        $this->assertEquals(Helpers::getHttpBinUrl() . '/anything/mixedParams/path/pathValue?queryStringParam=queryValue', CommonHelpers::sanitizeQueryParameters($response->res->url));
        $this->assertEquals('headerValue', $response->res->headers->headerparam);
        $this->assertEquals('queryValue', $response->res->args->queryStringParam);
    }

    public function testSimplePathParameterPrimitives(): void
    {
        CommonHelpers::recordTest('parameters-simple-path-parameter-primitives');

        $sdk = \OpenAPI\OpenAPI\SDK::builder()->setServerUrl(Helpers::getHttpBinUrl())->build();

        $this->assertInstanceOf(\OpenAPI\OpenAPI\SDK::class, $sdk);

        $response = $sdk->parameters->simplePathParameterPrimitives(true, 1, 1.1, 'test');

        $this->assertNotNull($response);
        $this->assertEquals(200, $response->httpMeta->response->getStatusCode());
        $this->assertNotNull($response->res);
        $this->assertEquals(Helpers::getHttpBinUrl() . '/anything/pathParams/str/test/bool/true/int/1/num/1.1', CommonHelpers::sanitizeQueryParameters($response->res->url));
    }

    public function testSimplePathParameterObjects(): void
    {
        CommonHelpers::recordTest('parameters-simple-path-parameter-objects');

        $sdk = \OpenAPI\OpenAPI\SDK::builder()->setServerUrl(Helpers::getHttpBinUrl())->build();

        $this->assertInstanceOf(\OpenAPI\OpenAPI\SDK::class, $sdk);

        $obj = Helpers::createSimpleObject();

        $response = $sdk->parameters->simplePathParameterObjects($obj, $obj);

        $this->assertNotNull($response);
        $this->assertEquals(200, $response->httpMeta->response->getStatusCode());
        $this->assertNotNull($response->res);
        $this->assertEquals(Helpers::getHttpBinUrl() . '/anything/pathParams/obj/any,any,bool,true,date,2020-01-01,dateTime,2020-01-01T00:00:00.000001Z,enum,one,float32,1.1,int,1,int32,1,int32Enum,55,intEnum,2,num,1.1,str,test,bigint,8821239038968084,bigintStr,"9223372036854775808",boolOpt,true,decimal,3.1415926535898,decimalStr,"3.14159265358979344719667586",float64Str,1.1,int64Str,100,strOpt,testOptional/objExploded/any=any,bool=true,date=2020-01-01,dateTime=2020-01-01T00:00:00.000001Z,enum=one,float32=1.1,int=1,int32=1,int32Enum=55,intEnum=2,num=1.1,str=test,bigint=8821239038968084,bigintStr="9223372036854775808",boolOpt=true,decimal=3.1415926535898,decimalStr="3.14159265358979344719667586",float64Str=1.1,int64Str=100,strOpt=testOptional', CommonHelpers::sanitizeQueryParameters($response->res->url));
    }

    public function testSimplePathParameterArrays(): void
    {
        CommonHelpers::recordTest('parameters-simple-path-parameter-arrays');

        $sdk = \OpenAPI\OpenAPI\SDK::builder()->setServerUrl(Helpers::getHttpBinUrl())->build();

        $this->assertInstanceOf(\OpenAPI\OpenAPI\SDK::class, $sdk);

        $response = $sdk->parameters->simplePathParameterArrays(['test', 'test2']);

        $this->assertNotNull($response);
        $this->assertEquals(200, $response->httpMeta->response->getStatusCode());
        $this->assertNotNull($response->res);
        $this->assertEquals(Helpers::getHttpBinUrl() . '/anything/pathParams/arr/test,test2', CommonHelpers::sanitizeQueryParameters($response->res->url));
    }

    public function testSimplePathParameterMaps(): void
    {
        CommonHelpers::recordTest('parameters-simple-path-parameter-maps');

        $sdk = \OpenAPI\OpenAPI\SDK::builder()->setServerUrl(Helpers::getHttpBinUrl())->build();

        $this->assertInstanceOf(\OpenAPI\OpenAPI\SDK::class, $sdk);

        $response = $sdk->parameters->simplePathParameterMaps(['test' => 'value', 'test2' => 'value2'], ['test' => 1, 'test2' => 2]);

        $this->assertNotNull($response);
        $this->assertEquals(200, $response->httpMeta->response->getStatusCode());
        $this->assertNotNull($response->res);
        $this->assertEquals(Helpers::getHttpBinUrl() . '/anything/pathParams/map/test,value,test2,value2/mapExploded/test=1,test2=2', CommonHelpers::sanitizeQueryParameters($response->res->url));
    }

    public function testPathParameterJson(): void
    {
        CommonHelpers::recordTest('parameters-path-parameter-json');

        $sdk = \OpenAPI\OpenAPI\SDK::builder()->setServerUrl(Helpers::getHttpBinUrl())->build();

        $this->assertInstanceOf(\OpenAPI\OpenAPI\SDK::class, $sdk);

        $response = $sdk->parameters->pathParameterJson(Helpers::createSimpleObject());

        $this->assertNotNull($response);
        $this->assertEquals(200, $response->httpMeta->response->getStatusCode());
        $this->assertNotNull($response->res);
        $this->assertEquals(Helpers::getHttpBinUrl() . '/anything/pathParams/json/{"any":"any","bool":true,"date":"2020-01-01","dateTime":"2020-01-01T00:00:00.000001Z","enum":"one","float32":1.1,"int":1,"int32":1,"int32Enum":55,"intEnum":2,"num":1.1,"str":"test","bigint":8821239038968084,"bigintStr":"9223372036854775808","boolOpt":true,"decimal":3.1415926535898,"decimalStr":"3.14159265358979344719667586","float64Str":"1.1","int64Str":"100","strOpt":"testOptional"}', CommonHelpers::sanitizeQueryParameters($response->res->url));
    }

    public function testFormQueryParamsPrimitive(): void
    {
        CommonHelpers::recordTest('parameters-form-query-params-primitive');

        $sdk = \OpenAPI\OpenAPI\SDK::builder()->setServerUrl(Helpers::getHttpBinUrl())->build();

        $this->assertInstanceOf(\OpenAPI\OpenAPI\SDK::class, $sdk);

        $response = $sdk->parameters->formQueryParamsPrimitive(true, 1, 1.1, 'test');

        $this->assertNotNull($response);
        $this->assertEquals(200, $response->httpMeta->response->getStatusCode());
        $this->assertNotNull($response->res);
        $this->assertEquals(Helpers::getHttpBinUrl() . '/anything/queryParams/form/primitive?boolParam=true&intParam=1&numParam=1.1&strParam=test', $response->res->url);
        $this->assertEquals('test', $response->res->args->strParam);
        $this->assertEquals('true', $response->res->args->boolParam);
        $this->assertEquals('1', $response->res->args->intParam);
        $this->assertEquals('1.1', $response->res->args->numParam);
    }

    public function testFormQueryParamsObject(): void
    {
        CommonHelpers::recordTest('parameters-form-query-params-object');

        $sdk = \OpenAPI\OpenAPI\SDK::builder()->setServerUrl(Helpers::getHttpBinUrl())->build();

        $this->assertInstanceOf(\OpenAPI\OpenAPI\SDK::class, $sdk);

        $obj = Helpers::createSimpleObject();

        $response = $sdk->parameters->formQueryParamsObject($obj, $obj);

        $this->assertNotNull($response);
        $this->assertEquals(200, $response->httpMeta->response->getStatusCode());
        $this->assertNotNull($response->res);
        $this->assertEquals(Helpers::getHttpBinUrl() . '/anything/queryParams/form/obj?any=any&bigint=8821239038968084&bigintStr="9223372036854775808"&bool=true&boolOpt=true&date=2020-01-01&dateTime=2020-01-01T00%3A00%3A00.000001Z&decimal=3.1415926535898&decimalStr="3.14159265358979344719667586"&enum=one&float32=1.1&float64Str=1.1&int=1&int32=1&int32Enum=55&int64Str=100&intEnum=2&num=1.1&objParam=any%2Cany%2Cbool%2Ctrue%2Cdate%2C2020-01-01%2CdateTime%2C2020-01-01T00%3A00%3A00.000001Z%2Cenum%2Cone%2Cfloat32%2C1.1%2Cint%2C1%2Cint32%2C1%2Cint32Enum%2C55%2CintEnum%2C2%2Cnum%2C1.1%2Cstr%2Ctest%2Cbigint%2C8821239038968084%2CbigintStr%2C"9223372036854775808"%2CboolOpt%2Ctrue%2Cdecimal%2C3.1415926535898%2CdecimalStr%2C"3.14159265358979344719667586"%2Cfloat64Str%2C1.1%2Cint64Str%2C100%2CstrOpt%2CtestOptional&str=test&strOpt=testOptional', CommonHelpers::sanitizeQueryParameters($response->res->url));
        $this->assertEquals('any', $response->res->args->any);
        $this->assertEquals(8821239038968084, $response->res->args->bigint);
        $this->assertEquals('"9223372036854775808"', $response->res->args->bigintStr);
        $this->assertEquals('true', $response->res->args->bool);
        $this->assertEquals('true', $response->res->args->boolOpt);
        $this->assertEquals('2020-01-01', $response->res->args->date);
        $this->assertEquals('2020-01-01T00:00:00.000001Z', $response->res->args->dateTime);
        $this->assertEquals('one', $response->res->args->enum);
        $this->assertEquals('1.1', $response->res->args->float32);
        $this->assertEquals('1', $response->res->args->int);
        $this->assertEquals('1', $response->res->args->int32);
        $this->assertEquals('55', $response->res->args->int32Enum);
        $this->assertEquals('2', $response->res->args->intEnum);
        $this->assertEquals('1.1', $response->res->args->num);
        $this->assertEquals('test', $response->res->args->str);
        $this->assertEquals('testOptional', $response->res->args->strOpt);
        $this->assertFalse(isset($response->res->args->intOptNull));
        $this->assertFalse(isset($response->res->args->numOptNull));
        $this->assertEquals('any,any,bool,true,date,2020-01-01,dateTime,2020-01-01T00:00:00.000001Z,enum,one,float32,1.1,int,1,int32,1,int32Enum,55,intEnum,2,num,1.1,str,test,bigint,8821239038968084,bigintStr,"9223372036854775808",boolOpt,true,decimal,3.1415926535898,decimalStr,"3.14159265358979344719667586",float64Str,1.1,int64Str,100,strOpt,testOptional', CommonHelpers::sanitizeQueryParameters($response->res->args->objParam));
    }

    public function testFormQueryParamsRefParamObject(): void
    {
        CommonHelpers::recordTest('parameters-form-query-params-ref-param-object');

        $sdk = \OpenAPI\OpenAPI\SDK::builder()->setServerUrl(Helpers::getHttpBinUrl())->build();

        $this->assertInstanceOf(\OpenAPI\OpenAPI\SDK::class, $sdk);

        $refObjParam = new \OpenAPI\OpenAPI\Models\Shared\RefQueryParamObj(
            bool: true,
            int: 1,
            num: 1.1,
            str: 'test',
        );

        $refObjParamExploded = new \OpenAPI\OpenAPI\Models\Shared\RefQueryParamObjExploded(
            bool: true,
            int: 1,
            num: 1.1,
            str: 'test'
        );

        $response = $sdk->parameters->formQueryParamsRefParamObject($refObjParam, $refObjParamExploded);

        $this->assertNotNull($response);
        $this->assertEquals(200, $response->httpMeta->response->getStatusCode());
        $this->assertNotNull($response->res);
        $this->assertEquals(Helpers::getHttpBinUrl() . '/anything/queryParams/form/refParamObject?bool=true&int=1&num=1.1&refObjParam=bool%2Ctrue%2Cint%2C1%2Cnum%2C1.1%2Cstr%2Ctest&str=test', CommonHelpers::sanitizeQueryParameters($response->res->url));
        $this->assertEquals('true', $response->res->args->bool);
        $this->assertEquals('1', $response->res->args->int);
        $this->assertEquals('1.1', $response->res->args->num);
        $this->assertEquals('test', $response->res->args->str);
        $this->assertEquals('bool,true,int,1,num,1.1,str,test', $response->res->args->refObjParam);
    }

    public function testFormQueryParamsArray(): void
    {
        CommonHelpers::recordTest('parameters-form-query-params-array');

        $sdk = \OpenAPI\OpenAPI\SDK::builder()->setServerUrl(Helpers::getHttpBinUrl())->build();

        $this->assertInstanceOf(\OpenAPI\OpenAPI\SDK::class, $sdk);

        $response = $sdk->parameters->formQueryParamsArray(['test', 'test2'], [1, 2]);

        $this->assertNotNull($response);
        $this->assertEquals(200, $response->httpMeta->response->getStatusCode());
        $this->assertNotNull($response->res);
        $this->assertEquals(Helpers::getHttpBinUrl() . '/anything/queryParams/form/array?arrParam=test%2Ctest2&arrParamExploded=1&arrParamExploded=2', CommonHelpers::sanitizeQueryParameters($response->res->url));
        $this->assertEquals('test,test2', $response->res->args->arrParam);
        $this->assertEquals(['1', '2'], $response->res->args->arrParamExploded);
    }

    public function testPipeDelimitedQueryParamsArray(): void
    {
        CommonHelpers::recordTest('parameters-pipe-query-params-array');

        $sdk = \OpenAPI\OpenAPI\SDK::builder()->setServerUrl(Helpers::getHttpBinUrl())->build();

        $obj = Helpers::createSimpleObject();

        $this->assertInstanceOf(\OpenAPI\OpenAPI\SDK::class, $sdk);

        $response = $sdk->parameters->pipeDelimitedQueryParamsArray(['test', 'test2'], [1, 2], ['key1' => 'val1', 'key2' => 'val2'], $obj);

        $this->assertNotNull($response);
        $this->assertEquals(200, $response->httpMeta->response->getStatusCode());
        $this->assertNotNull($response->res);
        $this->assertEquals(Helpers::getHttpBinUrl() . '/anything/queryParams/pipe/array?arrParam=test|test2&arrParamExploded=1&arrParamExploded=2&mapParam=key1|val1|key2|val2&objParam=any|any|bool|true|date|2020-01-01|dateTime|2020-01-01T00%3A00%3A00.000001Z|enum|one|float32|1.1|int|1|int32|1|int32Enum|55|intEnum|2|num|1.1|str|test|bigint|8821239038968084|bigintStr|"9223372036854775808"|boolOpt|true|decimal|3.1415926535898|decimalStr|"3.14159265358979344719667586"|float64Str|1.1|int64Str|100|strOpt|testOptional', CommonHelpers::sanitizeQueryParameters($response->res->url));
        $this->assertEquals('test|test2', $response->res->args->arrParam);
        $this->assertEquals(['1', '2'], $response->res->args->arrParamExploded);
    }

    public function testFormQueryParamsMap(): void
    {
        CommonHelpers::recordTest('parameters-form-query-params-map');

        $sdk = \OpenAPI\OpenAPI\SDK::builder()->setServerUrl(Helpers::getHttpBinUrl())->build();

        $this->assertInstanceOf(\OpenAPI\OpenAPI\SDK::class, $sdk);

        $response = $sdk->parameters->formQueryParamsMap(['test' => 'value', 'test2' => 'value2'], ['test' => 1, 'test2' => 2]);

        $this->assertNotNull($response);
        $this->assertEquals(200, $response->httpMeta->response->getStatusCode());
        $this->assertNotNull($response->res);
        $this->assertEquals(Helpers::getHttpBinUrl() . '/anything/queryParams/form/map?mapParam=test%2Cvalue%2Ctest2%2Cvalue2&test=1&test2=2', $response->res->url);
        $this->assertEquals(['test' => '1', 'test2' => '2', 'mapParam' => 'test,value,test2,value2'], $response->res->args);
    }

    public function testDeepObjectQueryParamsObject(): void
    {
        CommonHelpers::recordTest('parameters-deep-object-query-params-object');

        $sdk = \OpenAPI\OpenAPI\SDK::builder()->setServerUrl(Helpers::getHttpBinUrl())->build();

        $this->assertInstanceOf(\OpenAPI\OpenAPI\SDK::class, $sdk);

        $obj = Helpers::createSimpleObject();

        $objArrParam = new \OpenAPI\OpenAPI\Models\Operations\ObjArrParam(arr: ['test', 'test2']);

        $response = $sdk->parameters->deepObjectQueryParamsObject($obj, $objArrParam);

        $this->assertNotNull($response);
        $this->assertEquals(200, $response->httpMeta->response->getStatusCode());
        $this->assertNotNull($response->res);
        $this->assertEquals(Helpers::getHttpBinUrl() . '/anything/queryParams/deepObject/obj?objArrParam[arr]=test&objArrParam[arr]=test2&objParam[any]=any&objParam[bigintStr]="9223372036854775808"&objParam[bigint]=8821239038968084&objParam[boolOpt]=true&objParam[bool]=true&objParam[dateTime]=2020-01-01T00%3A00%3A00.000001Z&objParam[date]=2020-01-01&objParam[decimalStr]="3.14159265358979344719667586"&objParam[decimal]=3.1415926535898&objParam[enum]=one&objParam[float32]=1.1&objParam[float64Str]=1.1&objParam[int32Enum]=55&objParam[int32]=1&objParam[int64Str]=100&objParam[intEnum]=2&objParam[int]=1&objParam[num]=1.1&objParam[strOpt]=testOptional&objParam[str]=test', CommonHelpers::sanitizeQueryParameters($response->res->url));
        $this->assertEquals(['test', 'test2'], $response->res->args->objArrParamArr);
        $this->assertEquals('any', $response->res->args->objParamAny);
        $this->assertEquals('true', $response->res->args->objParamBoolOpt);
        $this->assertEquals('true', $response->res->args->objParamBool);
        $this->assertEquals('2020-01-01T00:00:00.000001Z', $response->res->args->objParamDateTime);
        $this->assertEquals('2020-01-01', $response->res->args->objParamDate);
        $this->assertEquals('one', $response->res->args->objParamEnum);
        $this->assertEquals('1.1', $response->res->args->objParamFloat32);
        $this->assertEquals('1', $response->res->args->objParamInt32);
        $this->assertEquals('1', $response->res->args->objParamInt);
        $this->assertEquals('2', $response->res->args->objParamIntEnum);
        $this->assertEquals('55', $response->res->args->objParamInt32Enum);
        $this->assertEquals('1.1', $response->res->args->objParamNum);
        $this->assertEquals('testOptional', $response->res->args->objParamStrOpt);
        $this->assertEquals('test', $response->res->args->objParamStr);
    }

    public function testDeepObjectQueryParamsMap(): void
    {
        CommonHelpers::recordTest('parameters-deep-object-query-params-map');

        $sdk = \OpenAPI\OpenAPI\SDK::builder()->setServerUrl(Helpers::getHttpBinUrl())->build();

        $this->assertInstanceOf(\OpenAPI\OpenAPI\SDK::class, $sdk);

        $response = $sdk->parameters->deepObjectQueryParamsMap(['test' => 'value', 'test2' => 'value2'], ['test' => ['test', 'test2'], 'test2' => ['test3', 'test4']]);

        $this->assertNotNull($response);
        $this->assertEquals(200, $response->httpMeta->response->getStatusCode());
        $this->assertNotNull($response->res);
        $this->assertEquals(Helpers::getHttpBinUrl() . '/anything/queryParams/deepObject/map?mapArrParam[test2]=test3&mapArrParam[test2]=test4&mapArrParam[test]=test&mapArrParam[test]=test2&mapParam[test2]=value2&mapParam[test]=value', CommonHelpers::sanitizeQueryParameters($response->res->url));
        $this->assertEquals(['mapArrParam[test]' => ['test', 'test2'], 'mapArrParam[test2]' => ['test3', 'test4'], 'mapParam[test]' => 'value', 'mapParam[test2]' => 'value2'], $response->res->args);
    }

    public function testJsonQueryParamsObject(): void
    {
        CommonHelpers::recordTest('parameters-json-query-params-object');

        $sdk = \OpenAPI\OpenAPI\SDK::builder()->setServerUrl(Helpers::getHttpBinUrl())->build();

        $this->assertInstanceOf(\OpenAPI\OpenAPI\SDK::class, $sdk);

        $simpleObj = Helpers::createSimpleObject();
        $deepObj = Helpers::createDeepObject();

        $response = $sdk->parameters->jsonQueryParamsObject($deepObj, $simpleObj);

        $this->assertNotNull($response);
        $this->assertEquals(200, $response->httpMeta->response->getStatusCode());
        $this->assertNotNull($response->res);
        $this->assertEquals(Helpers::getHttpBinUrl() . '/anything/queryParams/json/obj?deepObjParam={"any"%3A{"any"%3A"any"%2C"bool"%3Atrue%2C"date"%3A"2020-01-01"%2C"dateTime"%3A"2020-01-01T00%3A00%3A00.000001Z"%2C"enum"%3A"one"%2C"float32"%3A1.1%2C"int"%3A1%2C"int32"%3A1%2C"int32Enum"%3A55%2C"intEnum"%3A2%2C"num"%3A1.1%2C"str"%3A"test"%2C"bigint"%3A8821239038968084%2C"bigintStr"%3A"9223372036854775808"%2C"boolOpt"%3Atrue%2C"decimal"%3A3.1415926535898%2C"decimalStr"%3A"3.14159265358979344719667586"%2C"float64Str"%3A"1.1"%2C"int64Str"%3A"100"%2C"strOpt"%3A"testOptional"}%2C"arr"%3A[{"any"%3A"any"%2C"bool"%3Atrue%2C"date"%3A"2020-01-01"%2C"dateTime"%3A"2020-01-01T00%3A00%3A00.000001Z"%2C"enum"%3A"one"%2C"float32"%3A1.1%2C"int"%3A1%2C"int32"%3A1%2C"int32Enum"%3A55%2C"intEnum"%3A2%2C"num"%3A1.1%2C"str"%3A"test"%2C"bigint"%3A8821239038968084%2C"bigintStr"%3A"9223372036854775808"%2C"boolOpt"%3Atrue%2C"decimal"%3A3.1415926535898%2C"decimalStr"%3A"3.14159265358979344719667586"%2C"float64Str"%3A"1.1"%2C"int64Str"%3A"100"%2C"strOpt"%3A"testOptional"}%2C{"any"%3A"any"%2C"bool"%3Atrue%2C"date"%3A"2020-01-01"%2C"dateTime"%3A"2020-01-01T00%3A00%3A00.000001Z"%2C"enum"%3A"one"%2C"float32"%3A1.1%2C"int"%3A1%2C"int32"%3A1%2C"int32Enum"%3A55%2C"intEnum"%3A2%2C"num"%3A1.1%2C"str"%3A"test"%2C"bigint"%3A8821239038968084%2C"bigintStr"%3A"9223372036854775808"%2C"boolOpt"%3Atrue%2C"decimal"%3A3.1415926535898%2C"decimalStr"%3A"3.14159265358979344719667586"%2C"float64Str"%3A"1.1"%2C"int64Str"%3A"100"%2C"strOpt"%3A"testOptional"}]%2C"bool"%3Atrue%2C"int"%3A1%2C"map"%3A{"key"%3A{"any"%3A"any"%2C"bool"%3Atrue%2C"date"%3A"2020-01-01"%2C"dateTime"%3A"2020-01-01T00%3A00%3A00.000001Z"%2C"enum"%3A"one"%2C"float32"%3A1.1%2C"int"%3A1%2C"int32"%3A1%2C"int32Enum"%3A55%2C"intEnum"%3A2%2C"num"%3A1.1%2C"str"%3A"test"%2C"bigint"%3A8821239038968084%2C"bigintStr"%3A"9223372036854775808"%2C"boolOpt"%3Atrue%2C"decimal"%3A3.1415926535898%2C"decimalStr"%3A"3.14159265358979344719667586"%2C"float64Str"%3A"1.1"%2C"int64Str"%3A"100"%2C"strOpt"%3A"testOptional"}}%2C"num"%3A1.1%2C"obj"%3A{"any"%3A"any"%2C"bool"%3Atrue%2C"date"%3A"2020-01-01"%2C"dateTime"%3A"2020-01-01T00%3A00%3A00.000001Z"%2C"enum"%3A"one"%2C"float32"%3A1.1%2C"int"%3A1%2C"int32"%3A1%2C"int32Enum"%3A55%2C"intEnum"%3A2%2C"num"%3A1.1%2C"str"%3A"test"%2C"bigint"%3A8821239038968084%2C"bigintStr"%3A"9223372036854775808"%2C"boolOpt"%3Atrue%2C"decimal"%3A3.1415926535898%2C"decimalStr"%3A"3.14159265358979344719667586"%2C"float64Str"%3A"1.1"%2C"int64Str"%3A"100"%2C"strOpt"%3A"testOptional"}%2C"str"%3A"test"}&simpleObjParam={"any"%3A"any"%2C"bool"%3Atrue%2C"date"%3A"2020-01-01"%2C"dateTime"%3A"2020-01-01T00%3A00%3A00.000001Z"%2C"enum"%3A"one"%2C"float32"%3A1.1%2C"int"%3A1%2C"int32"%3A1%2C"int32Enum"%3A55%2C"intEnum"%3A2%2C"num"%3A1.1%2C"str"%3A"test"%2C"bigint"%3A8821239038968084%2C"bigintStr"%3A"9223372036854775808"%2C"boolOpt"%3Atrue%2C"decimal"%3A3.1415926535898%2C"decimalStr"%3A"3.14159265358979344719667586"%2C"float64Str"%3A"1.1"%2C"int64Str"%3A"100"%2C"strOpt"%3A"testOptional"}', $response->res->url);
        $s = JSON::createSerializer();
        $this->assertEquals($s->serialize($simpleObj, 'json'), $response->res->args->simpleObjParam);
        $this->assertEquals($s->serialize($deepObj, 'json'), $response->res->args->deepObjParam);
    }

    public function testMixedQueryParams(): void
    {
        CommonHelpers::recordTest('parameters-mixed-query-params');

        $sdk = \OpenAPI\OpenAPI\SDK::builder()->setServerUrl(Helpers::getHttpBinUrl())->build();

        $this->assertInstanceOf(\OpenAPI\OpenAPI\SDK::class, $sdk);

        $obj = Helpers::createSimpleObject();

        $response = $sdk->parameters->mixedQueryParams($obj, $obj, $obj);

        $this->assertNotNull($response);
        $this->assertEquals(200, $response->httpMeta->response->getStatusCode());
        $this->assertNotNull($response->res);
        $this->assertEquals(Helpers::getHttpBinUrl() . '/anything/queryParams/mixed?any=any&bigint=8821239038968084&bigintStr="9223372036854775808"&bool=true&boolOpt=true&date=2020-01-01&dateTime=2020-01-01T00%3A00%3A00.000001Z&decimal=3.1415926535898&decimalStr="3.14159265358979344719667586"&deepObjectParam[any]=any&deepObjectParam[bigintStr]="9223372036854775808"&deepObjectParam[bigint]=8821239038968084&deepObjectParam[boolOpt]=true&deepObjectParam[bool]=true&deepObjectParam[dateTime]=2020-01-01T00%3A00%3A00.000001Z&deepObjectParam[date]=2020-01-01&deepObjectParam[decimalStr]="3.14159265358979344719667586"&deepObjectParam[decimal]=3.1415926535898&deepObjectParam[enum]=one&deepObjectParam[float32]=1.1&deepObjectParam[float64Str]=1.1&deepObjectParam[int32Enum]=55&deepObjectParam[int32]=1&deepObjectParam[int64Str]=100&deepObjectParam[intEnum]=2&deepObjectParam[int]=1&deepObjectParam[num]=1.1&deepObjectParam[strOpt]=testOptional&deepObjectParam[str]=test&enum=one&float32=1.1&float64Str=1.1&int=1&int32=1&int32Enum=55&int64Str=100&intEnum=2&jsonParam={"any"%3A"any"%2C"bool"%3Atrue%2C"date"%3A"2020-01-01"%2C"dateTime"%3A"2020-01-01T00%3A00%3A00.000001Z"%2C"enum"%3A"one"%2C"float32"%3A1.1%2C"int"%3A1%2C"int32"%3A1%2C"int32Enum"%3A55%2C"intEnum"%3A2%2C"num"%3A1.1%2C"str"%3A"test"%2C"bigint"%3A8821239038968084%2C"bigintStr"%3A"9223372036854775808"%2C"boolOpt"%3Atrue%2C"decimal"%3A3.1415926535898%2C"decimalStr"%3A"3.14159265358979344719667586"%2C"float64Str"%3A"1.1"%2C"int64Str"%3A"100"%2C"strOpt"%3A"testOptional"}&num=1.1&str=test&strOpt=testOptional', CommonHelpers::sanitizeQueryParameters($response->res->url));

        $s = JSON::createSerializer();
        $this->assertEquals([
            'any' => 'any',
            'bool' => 'true',
            'boolOpt' => 'true',
            'date' => '2020-01-01',
            'dateTime' => '2020-01-01T00:00:00.000001Z',
            'deepObjectParam[any]' => 'any',
            'deepObjectParam[boolOpt]' => 'true',
            'deepObjectParam[bool]' => 'true',
            'deepObjectParam[dateTime]' => '2020-01-01T00:00:00.000001Z',
            'deepObjectParam[date]' => '2020-01-01',
            'deepObjectParam[enum]' => 'one',
            'deepObjectParam[float32]' => '1.1',
            'deepObjectParam[int32]' => '1',
            'deepObjectParam[int]' => '1',
            'deepObjectParam[int32Enum]' => '55',
            'deepObjectParam[intEnum]' => '2',
            'deepObjectParam[num]' => '1.1',
            'deepObjectParam[strOpt]' => 'testOptional',
            'deepObjectParam[str]' => 'test',
            'deepObjectParam[decimalStr]' => '"3.14159265358979344719667586"',
            'deepObjectParam[decimal]' => '3.1415926535898',
            'deepObjectParam[float64Str]' => '1.1',
            'deepObjectParam[int64Str]' => '100',
            'deepObjectParam[bigintStr]' => '"9223372036854775808"',
            'deepObjectParam[bigint]' => '8821239038968084',
            'float64Str' => '1.1',
            'int64Str' => '100',
            'enum' => 'one',
            'float32' => '1.1',
            'int' => '1',
            'int32' => '1',
            'int32Enum' => '55',
            'intEnum' => '2',
            'jsonParam' => $s->serialize($obj, 'json'),
            'num' => '1.1',
            'str' => 'test',
            'strOpt' => 'testOptional',
            'bigint' => '8821239038968084',
            'bigintStr' => '"9223372036854775808"',
            'decimal' => '3.1415926535898',
            'decimalStr' => '"3.14159265358979344719667586"',

        ], $response->res->args);
    }

    public function testHeaderParamsPrimitive(): void
    {
        CommonHelpers::recordTest('parameters-header-params-primitive');

        $sdk = \OpenAPI\OpenAPI\SDK::builder()->setServerUrl(Helpers::getHttpBinUrl())->build();

        $this->assertInstanceOf(\OpenAPI\OpenAPI\SDK::class, $sdk);

        $response = $sdk->parameters->headerParamsPrimitive(true, 0, 1.1, 'test');

        $this->assertNotNull($response);
        $this->assertEquals(200, $response->httpMeta->response->getStatusCode());
        $this->assertNotNull($response->res);
        $this->assertEquals('test', $response->res->headers->xHeaderString);
        $this->assertEquals('true', $response->res->headers->xHeaderBoolean);
        $this->assertEquals('0', $response->res->headers->xHeaderInteger);
        $this->assertEquals('1.1', $response->res->headers->xHeaderNumber);
    }

    public function testHeaderParamsEnum(): void
    {
        CommonHelpers::recordTest('parameters-header-params-enum');

        $sdk = \OpenAPI\OpenAPI\SDK::builder()->setServerUrl(Helpers::getHttpBinUrl())->build();

        $this->assertInstanceOf(\OpenAPI\OpenAPI\SDK::class, $sdk);

        $response = $sdk->parameters->headerParamsEnum(
            xHeaderEnum: HeaderEnum::FirstValue,
            xHeaderEnumOptional: HeaderEnum::SecondValue,
        );

        $this->assertNotNull($response);
        $this->assertEquals(200, $response->httpMeta->response->getStatusCode());
        $this->assertNotNull($response->res);
        $this->assertEquals('first-value', $response->res->headers->xHeaderEnum);
        $this->assertEquals('second-value', $response->res->headers->xHeaderEnumOptional);

        $response = $sdk->parameters->headerParamsEnum(xHeaderEnum: HeaderEnum::SecondValue);

        $this->assertNotNull($response);
        $this->assertEquals(200, $response->httpMeta->response->getStatusCode());
        $this->assertNotNull($response->res);
        $this->assertEquals('second-value', $response->res->headers->xHeaderEnum);
        $this->assertNull($response->res->headers->xHeaderEnumOptional);
    }

    public function testOptionalNullableSpecialHeaders(): void
    {
        CommonHelpers::recordTest('optional-nullable-special-header-params');

        $sdk = \OpenAPI\OpenAPI\SDK::builder()->setServerUrl(Helpers::getHttpBinUrl())->build();

        $this->assertInstanceOf(\OpenAPI\OpenAPI\SDK::class, $sdk);

        $response = $sdk->parameters->optionalNullableSpecialHeaders(
            new OptionalNullableSpecialHeadersRequest(
                bareBigintHeader: \Brick\Math\BigInteger::of('8821239038968084'),
                bareDateHeader: \Brick\DateTime\LocalDate::parse('2024-01-02'),
                bareDateTimeHeader: \DateTime::createFromFormat('Y-m-d\TH:i:s.up', '2024-01-02T03:04:05.000000Z'),
                bareDecimalHeader: \Brick\Math\BigDecimal::of('3.141592653589793'),
                wrappedBigintHeader: \Brick\Math\BigInteger::of('9223372036854775808'),
                wrappedDateTimeHeader: \DateTime::createFromFormat('Y-m-d\TH:i:s.up', '2024-02-03T04:05:06.000000Z'),
            ),
        );

        $this->assertNotNull($response);
        $this->assertEquals(200, $response->httpMeta->response->getStatusCode());
        $this->assertNotNull($response->res);
        $this->assertEquals('8821239038968084', $response->res->headers['Bare-Bigint-Header']);
        $this->assertEquals('2024-01-02', $response->res->headers['Bare-Date-Header']);
        $this->assertEquals('2024-01-02T03:04:05.000000Z', $response->res->headers['Bare-Date-Time-Header']);
        $this->assertEquals('3.141592653589793', $response->res->headers['Bare-Decimal-Header']);
        $this->assertEquals('9223372036854775808', $response->res->headers['Wrapped-Bigint-Header']);
        $this->assertEquals('2024-02-03T04:05:06.000000Z', $response->res->headers['Wrapped-Date-Time-Header']);

        $response = $sdk->parameters->optionalNullableSpecialHeaders(
            new OptionalNullableSpecialHeadersRequest(
                bareBigintHeader: \Brick\Math\BigInteger::of('8821239038968084'),
                bareDateHeader: \Brick\DateTime\LocalDate::parse('2024-01-02'),
                bareDateTimeHeader: \DateTime::createFromFormat('Y-m-d\TH:i:s.up', '2024-01-02T03:04:05.000000Z'),
                bareDecimalHeader: \Brick\Math\BigDecimal::of('3.141592653589793'),
            ),
        );

        $this->assertNotNull($response);
        $this->assertEquals(200, $response->httpMeta->response->getStatusCode());
        $this->assertNotNull($response->res);
        $this->assertEquals('8821239038968084', $response->res->headers['Bare-Bigint-Header']);
        $this->assertArrayNotHasKey('Wrapped-Bigint-Header', $response->res->headers);
        $this->assertArrayNotHasKey('Wrapped-Date-Time-Header', $response->res->headers);
    }

    public function testHeaderParamsStringFormats(): void
    {
        CommonHelpers::recordTest('parameters-header-params-string-formats');

        $sdk = \OpenAPI\OpenAPI\SDK::builder()->setServerUrl(Helpers::getHttpBinUrl())->build();

        $this->assertInstanceOf(\OpenAPI\OpenAPI\SDK::class, $sdk);

        $response = $sdk->parameters->headerParamsStringFormats(
            xHeaderBigintStr: \Brick\Math\BigInteger::of('9223372036854775808'),
            xHeaderDecimalStr: \Brick\Math\BigDecimal::of('3.14159265358979344719667586'),
            xHeaderIntEnum: HeaderIntEnum::Two,
        );

        $this->assertNotNull($response);
        $this->assertEquals(200, $response->httpMeta->response->getStatusCode());
        $this->assertNotNull($response->res);
        $this->assertEquals('9223372036854775808', $response->res->headers->xHeaderBigintStr);
        $this->assertEquals('3.14159265358979344719667586', $response->res->headers->xHeaderDecimalStr);
        $this->assertEquals('2', $response->res->headers->xHeaderIntEnum);
    }

    public function testHeaderParamsObject(): void
    {
        CommonHelpers::recordTest('parameters-header-params-object');

        $sdk = \OpenAPI\OpenAPI\SDK::builder()->setServerUrl(Helpers::getHttpBinUrl())->build();

        $this->assertInstanceOf(\OpenAPI\OpenAPI\SDK::class, $sdk);

        $obj = Helpers::createSimpleObject();

        $response = $sdk->parameters->headerParamsObject($obj, $obj);

        $this->assertNotNull($response);
        $this->assertEquals(200, $response->httpMeta->response->getStatusCode());
        $this->assertNotNull($response->res);
        $this->assertEquals('any,any,bool,true,date,2020-01-01,dateTime,2020-01-01T00:00:00.000001Z,enum,one,float32,1.1,int,1,int32,1,int32Enum,55,intEnum,2,num,1.1,str,test,bigint,8821239038968084,bigintStr,9223372036854775808,boolOpt,true,decimal,3.1415926535898,decimalStr,3.1415926535898,float64Str,1.1,int64Str,100,strOpt,testOptional', CommonHelpers::sanitizeQueryParameters($response->res->headers->xHeaderObj));
        $this->assertEquals('any=any,bool=true,date=2020-01-01,dateTime=2020-01-01T00:00:00.000001Z,enum=one,float32=1.1,int=1,int32=1,int32Enum=55,intEnum=2,num=1.1,str=test,bigint=8821239038968084,bigintStr=9223372036854775808,boolOpt=true,decimal=3.1415926535898,decimalStr=3.1415926535898,float64Str=1.1,int64Str=100,strOpt=testOptional', CommonHelpers::sanitizeQueryParameters($response->res->headers->xHeaderObjExplode));
    }

    public function testHeaderParamsMap(): void
    {
        CommonHelpers::recordTest('parameters-header-params-map');

        $sdk = \OpenAPI\OpenAPI\SDK::builder()->setServerUrl(Helpers::getHttpBinUrl())->build();

        $this->assertInstanceOf(\OpenAPI\OpenAPI\SDK::class, $sdk);

        $response = $sdk->parameters->headerParamsMap(['key1' => 'value1', 'key2' => 'value2'], ['test1' => 'val1', 'test2' => 'val2']);

        $this->assertNotNull($response);
        $this->assertEquals(200, $response->httpMeta->response->getStatusCode());
        $this->assertNotNull($response->res);
        $this->assertEquals('key1,value1,key2,value2', $response->res->headers->xHeaderMap);
        $this->assertEquals('test1=val1,test2=val2', $response->res->headers->xHeaderMapExplode);
    }

    public function testHeaderParamsArray(): void
    {
        CommonHelpers::recordTest('parameters-header-params-array');

        $sdk = \OpenAPI\OpenAPI\SDK::builder()->setServerUrl(Helpers::getHttpBinUrl())->build();

        $this->assertInstanceOf(\OpenAPI\OpenAPI\SDK::class, $sdk);

        $response = $sdk->parameters->headerParamsArray(['test1', 'test2']);

        $this->assertNotNull($response);
        $this->assertEquals(200, $response->httpMeta->response->getStatusCode());
        $this->assertNotNull($response->res);
        $this->assertEquals('test1,test2', $response->res->headers->xHeaderArray);
    }
    public function testParametersDeepObjectQueryParamsDeepObject(): void
    {
        CommonHelpers::recordTest('parameters-deep-object-query-params-deep-object');

        $sdk = \OpenAPI\OpenAPI\SDK::builder()->setServerUrl(Helpers::getHttpBinUrl())->build();

        $this->assertInstanceOf(\OpenAPI\OpenAPI\SDK::class, $sdk);

        $deepObject = new DeepObjectQueryParams(
            arr: ['test1', 'test2'],
            bool: true,
            int: 1,
            map: ['testkey1' => 'testvalue1', 'testkey2' => 'testvalue2'],
            num: 1.1,
            obj: Helpers::createSimpleObject(),
            oneof: 'test',
            oneofnestedobject: new DeepObjectQueryParams2(nested: 'test'),
            str: 'test',
        );
        $response = $sdk->parameters->deepObjectQueryParamsDeepObject(
            deepObj: $deepObject
        );

        $this->assertNotNull($response->httpMeta);
        $this->assertNotNull($response->httpMeta->response);
        $this->assertEquals(200, $response->httpMeta->response->getStatusCode());
        $this->assertNotNull($response->res);
        $this->assertEquals(['test1', 'test2'], $response->res->args->deepObjArr);
        $this->assertEquals('true', $response->res->args->deepObjBool);
        $this->assertEquals('1', $response->res->args->deepObjInt);
        $this->assertEquals('testvalue1', $response->res->args->deepObjMapTestkey1);
        $this->assertEquals('testvalue2', $response->res->args->deepObjMapTestkey2);
        $this->assertEquals('1.1', $response->res->args->deepObjNum);
        $this->assertEquals('any', $response->res->args->deepObjObjAny);
        $this->assertEquals('"9223372036854775808"', $response->res->args->deepObjObjBigintStr);
        $this->assertEquals('8821239038968084', $response->res->args->deepObjObjBigint);
        $this->assertEquals('true', $response->res->args->deepObjObjBoolOpt);
        $this->assertEquals('true', $response->res->args->deepObjObjBool);
        $this->assertEquals('2020-01-01T00:00:00.000001Z', $response->res->args->deepObjObjDateTime);
        $this->assertEquals('2020-01-01', $response->res->args->deepObjObjDate);
        $this->assertEquals('"3.14159265358979344719667586"', $response->res->args->deepObjObjDecimalStr);
        $this->assertEquals('3.1415926535898', $response->res->args->deepObjObjDecimal);
        $this->assertEquals('one', $response->res->args->deepObjObjEnum);
        $this->assertEquals('1.1', $response->res->args->deepObjObjFloat32);
        $this->assertEquals('1.1', $response->res->args->deepObjObjFloat64Str);
        $this->assertEquals('55', $response->res->args->deepObjObjInt32Enum);
        $this->assertEquals('1', $response->res->args->deepObjObjInt32);
        $this->assertEquals('100', $response->res->args->deepObjObjInt64Str);
        $this->assertEquals('2', $response->res->args->deepObjObjIntEnum);
        $this->assertEquals('1', $response->res->args->deepObjObjInt);
        $this->assertEquals('1.1', $response->res->args->deepObjObjNum);
        $this->assertEquals('testOptional', $response->res->args->deepObjObjStrOpt);
        $this->assertEquals('test', $response->res->args->deepObjObjStr);
        $this->assertEquals('test', $response->res->args->deepObjOneof);
        $this->assertEquals('test', $response->res->args->deepObjStr);
        $this->assertEquals(Helpers::getHttpBinUrl() . '/anything/queryParams/deepObject/deepObj?deepObj[arr]=test1&deepObj[arr]=test2&deepObj[bool]=true&deepObj[int]=1&deepObj[map][testkey1]=testvalue1&deepObj[map][testkey2]=testvalue2&deepObj[num]=1.1&deepObj[obj][any]=any&deepObj[obj][bigintStr]="9223372036854775808"&deepObj[obj][bigint]=8821239038968084&deepObj[obj][boolOpt]=true&deepObj[obj][bool]=true&deepObj[obj][dateTime]=2020-01-01T00%3A00%3A00.000001Z&deepObj[obj][date]=2020-01-01&deepObj[obj][decimalStr]="3.14159265358979344719667586"&deepObj[obj][decimal]=3.1415926535898&deepObj[obj][enum]=one&deepObj[obj][float32]=1.1&deepObj[obj][float64Str]=1.1&deepObj[obj][int32Enum]=55&deepObj[obj][int32]=1&deepObj[obj][int64Str]=100&deepObj[obj][intEnum]=2&deepObj[obj][int]=1&deepObj[obj][num]=1.1&deepObj[obj][strOpt]=testOptional&deepObj[obj][str]=test&deepObj[oneof]=test&deepObj[oneofnestedobject][nested]=test&deepObj[str]=test', CommonHelpers::sanitizeQueryParameters($response->res->url));
    }

}
