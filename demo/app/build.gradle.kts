import org.gradle.api.tasks.Exec

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.compose)
}

android {
    namespace = "com.raw.ndk.demo"
    compileSdk {
        version = release(37) {
            minorApiLevel = 1
        }
    }

    defaultConfig {
        applicationId = "com.raw.ndk.demo"
        minSdk = 29
        targetSdk = 36
        versionCode = 1
        versionName = "1.0"

        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"

        ndk {
            abiFilters += listOf("arm64-v8a")
        }
    }

    buildTypes {
        release {
            optimization {
                enable = false
            }
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_11
        targetCompatibility = JavaVersion.VERSION_11
    }
    buildFeatures {
        compose = true
    }
}

// ── Rust cargo-ndk build integration ──
val rustProjectDir = file("../rust")
val jniLibsDir = file("src/main/jniLibs/arm64-v8a")

tasks.register<Exec>("cargoBuildNdk") {
    group = "rust"
    description = "Cross-compiles the Rust cdylib via cargo-ndk for arm64-v8a"
    workingDir = rustProjectDir
    val ndkHome = providers.environmentVariable("ANDROID_NDK_HOME")
        .orElse(System.getenv("ANDROID_NDK_HOME") ?: "")
    val libclangPath = providers.environmentVariable("LIBCLANG_PATH")
        .orElse(System.getenv("LIBCLANG_PATH") ?: "")

    environment("CARGO_TERM_COLOR", "always")
    if (ndkHome.isPresent && ndkHome.get().isNotEmpty()) {
        environment("ANDROID_NDK_HOME", ndkHome.get())
    }
    if (libclangPath.isPresent && libclangPath.get().isNotEmpty()) {
        environment("LIBCLANG_PATH", libclangPath.get())
    }

    commandLine("cargo", "ndk", "-t", "arm64-v8a", "build", "--release")

    outputs.dir(file("${rustProjectDir}/target/aarch64-linux-android/release"))
}

tasks.register<Copy>("copyNdkLib") {
    group = "rust"
    description = "Copies the built .so into jniLibs"
    from(file("${rustProjectDir}/target/aarch64-linux-android/release")) {
        include("libraw_ndk_demo.so")
    }
    into(jniLibsDir)
    dependsOn("cargoBuildNdk")
}

tasks.named("preBuild") {
    dependsOn("copyNdkLib")
}

dependencies {
    implementation(platform(libs.androidx.compose.bom))
    implementation(libs.androidx.activity.compose)
    implementation(libs.androidx.compose.material3)
    implementation(libs.androidx.compose.ui)
    implementation(libs.androidx.compose.ui.graphics)
    implementation(libs.androidx.compose.ui.tooling.preview)
    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.lifecycle.runtime.ktx)
    implementation(libs.androidx.navigation.compose)
    testImplementation(libs.junit)
    androidTestImplementation(platform(libs.androidx.compose.bom))
    androidTestImplementation(libs.androidx.compose.ui.test.junit4)
    androidTestImplementation(libs.androidx.espresso.core)
    androidTestImplementation(libs.androidx.junit)
    debugImplementation(libs.androidx.compose.ui.test.manifest)
    debugImplementation(libs.androidx.compose.ui.tooling)
}
