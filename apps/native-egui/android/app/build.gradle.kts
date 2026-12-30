import groovy.json.JsonSlurper
plugins { id("com.android.application"); id("org.jetbrains.kotlin.android") }
val product = JsonSlurper().parse(rootProject.file("../../../product.json")) as Map<*, *>
val identity = JsonSlurper().parse(rootProject.file("../../../config/native-identity.json")) as Map<*, *>
android {
    namespace = "io.github.zocs.inoutnext"
    compileSdk = 36
    ndkVersion = "28.2.13676358"
    defaultConfig {
        applicationId = (identity["application_id"] as String) + ".preview"
        minSdk = 26
        targetSdk = 36
        versionCode = 100011
        versionName = product["version"] as String
        resValue("string", "inout_display_name", product["name"] as String)
        ndk { abiFilters += "arm64-v8a" }
    }
    buildTypes { getByName("release") { isMinifyEnabled = false } }
    compileOptions { sourceCompatibility = JavaVersion.VERSION_17; targetCompatibility = JavaVersion.VERSION_17 }
    kotlinOptions { jvmTarget = "17" }
    packaging { jniLibs.useLegacyPackaging = false }
}
dependencies {
    implementation("androidx.games:games-activity:4.4.0")
    implementation("androidx.appcompat:appcompat:1.7.1")
    implementation("androidx.core:core:1.17.0")
}
