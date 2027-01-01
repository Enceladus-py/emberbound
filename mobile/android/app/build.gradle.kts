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

// The number of a build for others to install, `-Pbuild=512`: later ones
// install over earlier ones.
val buildNumber = providers.gradleProperty("build").getOrElse("")

// The first builds had their date for a version code (20261224):
// numbered on from above it, so that these install over those.
val firstVersionCode = 30_000_000

// The key release APKs are signed with, from the environment; without it,
// this computer's debug key, for trying a release out.
val keystore: String? = System.getenv("ALAZ_KEYSTORE")

// The game's version comes from the workspace's Cargo.toml.
val gameVersion = Regex("""(?m)^version = "(\d+)\.(\d+)\.(\d+)"""")
    .find(repository.resolve("Cargo.toml").readText())
    ?.groupValues
    ?: error("no version in Cargo.toml")

// Google's IDs of the game and its achievements, as the Play Console gives them
// (docs/mobile.md). Without the file the game doesn't speak of Google Play Games.
val gamesIds: Map<String, String> = rootDir.resolve("games-ids.xml")
    .takeIf(File::exists)
    ?.let { file ->
        Regex("""<string name="(\w+)"[^>]*>([\w-]+)</string>""").findAll(file.readText())
            .associate { it.groupValues[1] to it.groupValues[2] }
    }
    ?: emptyMap()
val gamesProject = gamesIds["app_id"].orEmpty()

android {
    namespace = "io.github.enceladuspy.alaz"
    compileSdk = 36
    // r28 and later align the library for phones with 16 KB memory pages.
    ndkVersion = "28.2.13676358"

    defaultConfig {
        // Google Play's ID of the game, for good once a build is uploaded (#74).
        // The code's own package (`namespace`) need not match it.
        applicationId = "com.kozragames.alazar"
        // The audio (AAudio) needs Android 8.
        minSdk = 26
        targetSdk = 36
        versionName = gameVersion.drop(1).joinToString(".") + if (buildNumber.isEmpty()) "" else "-build.$buildNumber"
        versionCode = if (buildNumber.isEmpty()) {
            gameVersion.drop(1).fold(0) { code, part -> code * 100 + part.toInt() }
        } else {
            firstVersionCode + buildNumber.toInt()
        }
        ndk { abiFilters += abis }
        resValue("string", "play_games_project", gamesProject.ifEmpty { "0" })
        buildConfigField("String", "PLAY_GAMES_PROJECT", "\"$gamesProject\"")
        buildConfigField(
            "String",
            "PLAY_GAMES_ACHIEVEMENTS",
            gamesIds.filterKeys { it.startsWith("achievement_") }
                .map { (name, id) -> "$name=$id" }
                .joinToString("\\n", "\"", "\""),
        )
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
            // Short enough for a home screen, which cuts names at about 11
            // letters; the store title is the whole "Alazar: Dragon of Embers".
            resValue("string", "app_name", "Alazar")
        }
        create("everything") {
            dimension = "edition"
            applicationIdSuffix = ".test"
            buildConfigField("boolean", "TEST_EDITION", "true")
            resValue("string", "app_name", "Alazar TEST")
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
    // Google Play Games, for players who link the game to it (PlayGamesAccount).
    implementation("com.google.android.gms:play-services-games-v2:22.1.0")
    // One Kotlin library for all of the above: older ones ask for parts since merged.
    implementation(platform("org.jetbrains.kotlin:kotlin-bom:1.8.22"))
}

/** Builds the game's native library with cargo-ndk, for the APK to pack. */
abstract class CargoNdk @Inject constructor(private val exec: ExecOperations) : DefaultTask() {
    @get:Input abstract val abis: ListProperty<String>
    @get:Input abstract val cargoArguments: ListProperty<String>
    @get:Input abstract val buildNumber: Property<String>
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
            // Shown in the game's settings.
            environment("ALAZ_BUILD", buildNumber.get())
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
    buildNumber.set(this@Build_gradle.buildNumber)
    cargoArguments.set(
        listOf("-p", "emberbound_android", "--profile", cargoProfile, "--locked") +
            if (cargoFeatures.isEmpty()) emptyList() else listOf("--features", cargoFeatures),
    )
    // Cargo knows best what changed.
    outputs.upToDateWhen { false }
}

/** Takes the loading screen's sprites and font out of the web page. */
abstract class LoadingArt : DefaultTask() {
    @get:InputFile abstract val page: RegularFileProperty
    @get:OutputDirectory abstract val assets: DirectoryProperty

    @TaskAction
    fun write() {
        val page = page.get().asFile.readText()
        val art = page.substringAfter("// <loading-art>", "").substringBefore("// </loading-art>", "")
        check(art.isNotBlank()) { "index.html has no <loading-art> lines" }
        assets.get().file("loading-art.txt").asFile.writeText(art)
    }
}

val loadingArt = tasks.register<LoadingArt>("loadingArt") {
    description = "Takes the loading screen's art out of the web page."
    page.set(this@Build_gradle.repository.resolve("index.html"))
}

androidComponents.onVariants { variant ->
    variant.sources.jniLibs?.addGeneratedSourceDirectory(cargoNdk, CargoNdk::libraries)
    variant.sources.assets?.addGeneratedSourceDirectory(loadingArt, LoadingArt::assets)
}

/** Checks what the libraries add to the app: the privacy policy names the only
 * permissions it has, and nothing may sign a player in unasked. */
abstract class CheckManifest : DefaultTask() {
    @get:InputFile abstract val manifest: RegularFileProperty
    @get:Input abstract val applicationId: Property<String>

    @TaskAction
    fun look() {
        val text = manifest.get().asFile.readText()
        val own = applicationId.get()
        val asks = Regex("""<uses-permission[^>]*android:name="([^"]+)"""").findAll(text)
            .map { it.groupValues[1] }
            .filterNot { it.startsWith(own) }
            .toSet()
        val known = setOf("android.permission.VIBRATE", "android.permission.INTERNET")
        check(asks == known) { "the app asks for $asks: the privacy policy (docs/store) names $known" }
        val starters = Regex("""<provider[^>]*android:name="(com\.google\.android\.gms\.games[^"]*)"""").findAll(text)
            .map { it.groupValues[1] }
            .toList()
        check(starters.isEmpty()) { "$starters would start Google Play Games with the app: take it out in AndroidManifest.xml" }
    }
}

androidComponents.onVariants { variant ->
    val name = variant.name.replaceFirstChar(Char::uppercase)
    // Not check…Manifest, which the Android plugin has of its own.
    tasks.register<CheckManifest>("inspect${name}Manifest") {
        description = "Checks the permissions and providers of the finished manifest."
        manifest.set(variant.artifacts.get(com.android.build.api.artifact.SingleArtifact.MERGED_MANIFEST))
        applicationId.set(variant.applicationId)
    }
}
