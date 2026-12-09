declare(strict_types=1);

namespace OpenAPI\OpenAPI\Tests;

use OpenAPI\OpenAPI\Models\Operations;
use OpenAPI\OpenAPI\SDK;
use OpenAPI\OpenAPI\Tests\Helpers\Helpers;
use PHPUnit\Framework\Attributes\TestWith;
use PHPUnit\Framework\TestCase;

final class MethodsTest extends TestCase
{
    #[TestWith(['HEAD'])]
    #[TestWith(['OPTIONS'])]
    public function testMethodWithoutResponseBody(string $verb): void
    {
        $serverUrl = Helpers::getApiTestServiceUrl();
        $methods = SDK::builder()->setServerUrl($serverUrl)->build()->methods;

        $response = match ($verb) {
            'HEAD' => $methods->methodHead($serverUrl),
            'OPTIONS' => $methods->methodOptions($serverUrl),
        };

        $this->assertSame($verb, $response->httpMeta->request->getMethod());
        $this->assertSame(200, $response->httpMeta->response->getStatusCode());
        CommonHelpers::recordTest('method-'.strtolower($verb));
    }

    #[TestWith(['POST'])]
    #[TestWith(['PUT'])]
    #[TestWith(['PATCH'])]
    #[TestWith(['DELETE'])]
    public function testMethodWithJsonBody(string $verb): void
    {
        $serverUrl = Helpers::getApiTestServiceUrl();
        $methods = SDK::builder()->setServerUrl($serverUrl)->build()->methods;

        $response = match ($verb) {
            'POST' => $methods->methodPost(new Operations\MethodPostRequestBody(id: 'test123'), $serverUrl),
            'PUT' => $methods->methodPut(new Operations\MethodPutRequestBody(id: 'test123'), $serverUrl),
            'PATCH' => $methods->methodPatch(new Operations\MethodPatchRequestBody(id: 'test123'), $serverUrl),
            'DELETE' => $methods->methodDelete(new Operations\MethodDeleteRequestBody(id: 'test123'), $serverUrl),
        };

        $this->assertSame($verb, $response->httpMeta->request->getMethod());
        $this->assertSame(200, $response->httpMeta->response->getStatusCode());
        $this->assertSame(['id' => 'test123'], json_decode((string) $response->httpMeta->request->getBody(), true, flags: JSON_THROW_ON_ERROR));
        $this->assertSame('application/json', $response->httpMeta->response->getHeaderLine('Content-Type'));
        $this->assertSame('OK', $response->object->status);
        CommonHelpers::recordTest('method-'.strtolower($verb));
    }
}
