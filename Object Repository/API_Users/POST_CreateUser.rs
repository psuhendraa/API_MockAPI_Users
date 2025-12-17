<?xml version="1.0" encoding="UTF-8"?>
<WebServiceRequestEntity>
   <description></description>
   <name>POST_CreateUser</name>
   <tag></tag>
   <elementGuidId>0e8b231c-6a39-45af-b3a0-becd4be2db71</elementGuidId>
   <selectorMethod>BASIC</selectorMethod>
   <smartLocatorEnabled>false</smartLocatorEnabled>
   <useRalativeImagePath>false</useRalativeImagePath>
   <autoUpdateContent>false</autoUpdateContent>
   <connectionTimeout>-1</connectionTimeout>
   <followRedirects>true</followRedirects>
   <httpBody></httpBody>
   <httpBodyContent>{
  &quot;text&quot;: &quot;{\n  \&quot;name\&quot;: \&quot;Budak testing\&quot;,\n  \&quot;job\&quot;: \&quot;QA Tester\&quot;,\n  \&quot;salary\&quot;: 999\n}\n&quot;,
  &quot;contentType&quot;: &quot;application/json&quot;,
  &quot;charset&quot;: &quot;UTF-8&quot;
}</httpBodyContent>
   <httpBodyType>text</httpBodyType>
   <httpHeaderProperties>
      <isSelected>true</isSelected>
      <matchCondition>equals</matchCondition>
      <name>Content-Type</name>
      <type>Main</type>
      <value>application/json</value>
      <webElementGuid>9c8e3c2d-606c-495e-8f12-7b2721e10a7e</webElementGuid>
   </httpHeaderProperties>
   <httpHeaderProperties>
      <isSelected>true</isSelected>
      <matchCondition>equals</matchCondition>
      <name>Accept</name>
      <type>Main</type>
      <value>application/json</value>
      <webElementGuid>4d9d5c26-63e6-4abc-86ac-2d91063c3a68</webElementGuid>
   </httpHeaderProperties>
   <katalonVersion>10.3.2</katalonVersion>
   <maxResponseSize>-1</maxResponseSize>
   <migratedVersion>5.4.1</migratedVersion>
   <path></path>
   <restRequestMethod>POST</restRequestMethod>
   <restUrl>${baseUrl}</restUrl>
   <serviceType>RESTful</serviceType>
   <soapBody></soapBody>
   <soapHeader></soapHeader>
   <soapRequestMethod></soapRequestMethod>
   <soapServiceEndpoint></soapServiceEndpoint>
   <soapServiceFunction></soapServiceFunction>
   <socketTimeout>-1</socketTimeout>
   <useServiceInfoFromWsdl>true</useServiceInfoFromWsdl>
   <variables>
      <defaultValue>GlobalVariable.baseUrl</defaultValue>
      <description></description>
      <id>621b88a8-9209-4b15-97a3-9eb9ec1b85d0</id>
      <masked>false</masked>
      <name>baseUrl</name>
   </variables>
   <verificationScript>import static org.assertj.core.api.Assertions.*

import com.kms.katalon.core.testobject.RequestObject
import com.kms.katalon.core.testobject.ResponseObject
import com.kms.katalon.core.webservice.keyword.WSBuiltInKeywords as WS
import com.kms.katalon.core.webservice.verification.WSResponseManager

import groovy.json.JsonSlurper
import internal.GlobalVariable as GlobalVariable

RequestObject request = WSResponseManager.getInstance().getCurrentRequest()

ResponseObject response = WSResponseManager.getInstance().getCurrentResponse()

// ✅ STATUS CODE (WAJIB ADA)
int EXPECTED = 201
assert response.getStatusCode() == EXPECTED :
  &quot;Expected ${EXPECTED}, got ${response.getStatusCode()}&quot;

// helper ISO date
boolean isIsoDate(String s) {
  try { java.time.Instant.parse(s); return true } catch(Exception e) { return false }
}

// ✅ SCHEMA VALIDATION
def u = new JsonSlurper().parseText(response.getResponseText())
assert u instanceof Map : &quot;Response harus object/map&quot;

// Field wajib + type
assert u.containsKey('id')
assert u.id instanceof String
assert (u.id as String).trim().size() > 0 : &quot;id tidak boleh kosong&quot;

assert u.containsKey('createdAt')
assert u.createdAt instanceof String
assert isIsoDate(u.createdAt as String) : &quot;createdAt harus ISO date, got: ${u.createdAt}&quot;

assert u.containsKey('name')
assert u.name instanceof String
assert (u.name as String).trim().size() > 0 : &quot;name tidak boleh kosong&quot;

assert u.containsKey('job')
assert u.job instanceof String
assert (u.job as String).trim().size() > 0 : &quot;job tidak boleh kosong&quot;

assert u.containsKey('salary')
assert u.salary instanceof Number : &quot;salary harus Number&quot;</verificationScript>
   <wsdlAddress></wsdlAddress>
</WebServiceRequestEntity>
