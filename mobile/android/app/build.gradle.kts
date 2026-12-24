import org.gradle.process.ExecOperations
import javax.inject.Inject

plugins {
    id("com.android.application")
}

val repository: File = rootDir.resolve("../..").canonicalFile

// Which phones to build for: arm64-v8a (every phone of the last years), or
// x86_64 for the emulator on a PC: `-Pabi=x86_64`, or both, comma-separated.
val abis = providers.gradleProperty("abi").getOrElse("arm64-v8a").split(",").map(String::trim)

// The cargo profile of the game's library. `release` is what players get;
// `-PcargoProfile=sim` builds faster while working on it.
val cargoProfile = providers.gradleProperty("cargoProfile").getOrElse("release")

// Cargo features, such as `-PcargoFeatures=cheats` for the debug keys.
val cargoFeatures = providers.gradleProperty("cargoFeatures").getOrElse("")

// A nightly build's date, `-Pnightly=20261224`: later nights install over
// earlier ones.
val nightly = providers.gradleProperty("nightly").getOrElse("")

// The key release APKs are signed with, from the environment; without it,
// this computer's debug key, for trying a release out.
val keystore: String? = System.getenv("ALAZ_KEYSTORE")

// The game's version comes from the workspace's Cargo.toml.
val gameVersion = Regex("""(?m)^version = "(\d+)\.(\d+)\.(\d+)"""")
    .find(repository.resolve("Cargo.toml").readText())
    ?.groupValues
    ?: error("no version in Cargo.toml")

android {
    namespace = "io.github.enceladuspy.alaz"
    compileSdk = 35
    // r28 and later align the library for phones with 16 KB memory pages.
    ndkVersion = "28.2.13676358"

    defaultConfig {
        // Not final: the store ID is chosen with the first store upload (#74).
        applicationId = "io.github.enceladuspy.alaz"
        // The audio (AAudio) needs Android 8.
        minSdk = 26
        targetSdk = 35
        versionName = gameVersion.drop(1).joinToString(".") + if (nightly.isEmpty()) "" else "-$nightly"
        versionCode = nightly.toIntOrNull() ?: gameVersion.drop(1).fold(0) { code, part -> code * 100 + part.toInt() }
        ndk { abiFilters += abis }
    }

    signingConfigs {
        if (keystore != null) {
            create("ours") {
                storeFile = file(keystore)
                storePassword = System.getenv("ALAZ_KEYSTORE_PASSWORD")
                keyAlias = System.getenv("ALAZ_KEY_ALIAS")
                keyPassword = System.getenv("ALAZ_KEYSTORE_PASSWORD")
            }
        }
    }

    buildTypes {
        debug { applicationIdSuffix = ".debug" }
        release { signingConfig = signingConfigs.getByName(if (keystore != null) "ours" else "debug") }
    }

    // Two apps around one library, side by side on a phone with saves of
    // their own: the game, and one with everything open for trying things out.
    flavorDimensions += "edition"
    productFlavors {
        create("game") {
            dimension = "edition"
            buildConfigField("boolean", "TEST_EDITION", "false")
            resValue("string", "app_name", "Alaz: Dragon Bond")
        }
        create("everything") {
            dimension = "edition"
            applicationIdSuffix = ".test"
            buildConfigField("boolean", "TEST_EDITION", "true")
            resValue("string", "app_name", "Alaz TEST")
        }
    }

    buildFeatures {
        buildConfig = true
        resValues = true
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

dependencies {
    // Bevy's `android-activity` crate brings the native half of this exact version.
    implementation("androidx.games:games-activity:4.4.0")
    implementation("androidx.appcompat:appcompat:1.7.0")
    implementation("androidx.core:core:1.15.0")
    // One Kotlin library for all of the above: older ones ask for parts since merged.
    implementation(platform("org.jetbrains.kotlin:kotlin-bom:1.8.22"))
}

/** Builds the game's native library with cargo-ndk, for the APK to pack. */
abstract class CargoNdk @Inject constructor(private val exec: ExecOperations) : DefaultTask() {
    @get:Input abstract val abis: ListProperty<String>
    @get:Input abstract val cargoArguments: ListProperty<String>
    @get:Internal abstract val repository: DirectoryProperty
    @get:Internal abstract val ndk: DirectoryProperty
    @get:OutputDirectory abstract val libraries: DirectoryProperty

    @TaskAction
    fun build() {
        // A library left from another `-Pabi` must not end up in the APK.
        libraries.get().asFile.deleteRecursively()
        exec.exec {
            workingDir = repository.get().asFile
            environment("ANDROID_NDK_HOME", ndk.get().asFile.path)
            commandLine(
                listOf("cargo", "ndk", "--platform", "26", "-o", libraries.get().asFile.path) +
                    abis.get().flatMap { listOf("-t", it) } + "build" + cargoArguments.get(),
            )
        }
    }
}

val cargoNdk = tasks.register<CargoNdk>("cargoNdk") {
    description = "Builds the game's native library."
    repository.set(this@Build_gradle.repository)
    ndk.set(androidComponents.sdkComponents.ndkDirectory)
    abis.set(this@Build_gradle.abis)
    cargoArguments.set(
        listOf("-p", "emberbound_android", "--profile", cargoProfile, "--locked") +
            if (cargoFeatures.isEmpty()) emptyList() else listOf("--features", cargoFeatures),
    )
    // Cargo knows best what changed.
    outputs.upToDateWhen { false }
}

/** Takes the loading screen out of the web page, for the app to show it. */
abstract class LoadingPage : DefaultTask() {
    @get:InputFile abstract val page: RegularFileProperty
    @get:OutputDirectory abstract val assets: DirectoryProperty

    @TaskAction
    fun write() {
        val page = page.get().asFile.readText()
        fun part(from: String, to: String): String {
            val start = page.indexOf(from)
            val end = page.indexOf(to, start)
            check(start >= 0 && end >= 0) { "index.html has no $from ... $to" }
            return page.substring(start, end + to.length)
        }
        // The game's canvas, the loading screen and its script, but not the
        // request to turn the phone: the app is always in landscape.
        val body = part("<div id=\"frame\">", "</script>").lines().filterNot { "id=\"rotate\"" in it }
        assets.get().file("loading.html").asFile.writeText(
            "<!doctype html>\n<html><head><meta charset=\"utf-8\" />" +
                "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\" />\n" +
                part("<style>", "</style>") + "\n</head><body>\n" + body.joinToString("\n") + "\n</body></html>\n",
        )
    }
}

val loadingPage = tasks.register<LoadingPage>("loadingPage") {
    description = "Takes the loading screen out of the web page."
    page.set(this@Build_gradle.repository.resolve("index.html"))
}

androidComponents.onVariants { variant ->
    variant.sources.jniLibs?.addGeneratedSourceDirectory(cargoNdk, CargoNdk::libraries)
    variant.sources.assets?.addGeneratedSourceDirectory(loadingPage, LoadingPage::assets)
}
