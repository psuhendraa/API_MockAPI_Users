import com.kms.katalon.core.util.KeywordUtil
import com.kms.katalon.core.testobject.TestObject
import com.kms.katalon.core.webservice.keyword.WSBuiltInKeywords as WS
import com.kms.katalon.core.webservice.verification.WSResponseManager
import groovy.json.JsonSlurper

class ApiHelper {

	static def sendWithErrorHandling(TestObject to, Map vars = [:]) {
		try {
			def resp = WS.sendRequest(to, vars)
			int code = resp.getStatusCode()

			// Error Handling (MockAPI Default)
			if (code == 404) {
				KeywordUtil.markWarning("404 Not Found - ID tidak ada. Response: " + resp.getResponseText())
				return resp
			}
			if (code == 400) {
				KeywordUtil.markWarning("400 Bad Request - Input invalid. Response: " + resp.getResponseText())
				return resp
			}
			if (code >= 500) {
				KeywordUtil.markFailed("5xx Server Error. Response: " + resp.getResponseText())
				return resp
			}

			return resp
		} catch (Exception e) {
			KeywordUtil.markFailed("Exception saat call API: " + e.getMessage())
			throw e
		}
	}

	static def parseJson(String text) {
		return new JsonSlurper().parseText(text)
	}

	static def assertFieldNotNull(def json, String fieldName) {
		assert json[fieldName] != null : "Field '${fieldName}' harus ada & tidak null"
	}

	static def assertNumber(def json, String fieldName) {
		assert (json[fieldName] instanceof Number) : "Field '${fieldName}' harus Number"
	}
}
