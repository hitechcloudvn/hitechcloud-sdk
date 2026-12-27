import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    kotlin("jvm") version "2.1.0"
    `java-library`
    `maven-publish`
}

group = "vn.hitechcloud"
version = "2.2.0"

repositories {
    mavenCentral()
}

dependencies {
    api("org.jetbrains.kotlinx:kotlinx-coroutines-core:1.9.0")
    api("org.jetbrains.kotlinx:kotlinx-serialization-json:1.7.3")
    api("com.squareup.okhttp3:okhttp:4.12.0")
    testImplementation(kotlin("test"))
    testImplementation("com.squareup.okhttp3:mockwebserver:4.12.0")
}

java {
    // Java 8 bytecode: usable from Android (minSdk 21+) and every JVM 8+.
    sourceCompatibility = JavaVersion.VERSION_1_8
    targetCompatibility = JavaVersion.VERSION_1_8
    withSourcesJar()
    withJavadocJar()
}

kotlin {
    compilerOptions {
        jvmTarget.set(JvmTarget.JVM_1_8)
    }
    // examples/ is compiled with the tests so the example always matches the API
    sourceSets["test"].kotlin.srcDir("examples")
}

tasks.test {
    useJUnitPlatform()
}

publishing {
    publications {
        create<MavenPublication>("maven") {
            artifactId = "hitechcloud-sdk-kotlin"
            from(components["java"])
            pom {
                name.set("HiTechCloud User API Kotlin SDK")
                description.set("Official Kotlin SDK (JVM and Android) for the HiTechCloud User API")
                url.set("https://github.com/hitechcloudvn/hitechcloud-sdk")
                licenses {
                    license {
                        name.set("MIT License")
                        url.set("https://opensource.org/licenses/MIT")
                    }
                }
                developers {
                    developer {
                        name.set("HiTechCloud")
                        email.set("support@hitechcloud.vn")
                        organization.set("HiTechCloud")
                        organizationUrl.set("https://hitechcloud.vn")
                    }
                }
                scm {
                    connection.set("scm:git:https://github.com/hitechcloudvn/hitechcloud-sdk.git")
                    developerConnection.set("scm:git:https://github.com/hitechcloudvn/hitechcloud-sdk.git")
                    url.set("https://github.com/hitechcloudvn/hitechcloud-sdk")
                }
            }
        }
    }
    repositories {
        // GitHub Packages: used by the release workflow with GITHUB_TOKEN
        maven {
            name = "GitHubPackages"
            url = uri("https://maven.pkg.github.com/hitechcloudvn/hitechcloud-sdk")
            credentials {
                username = System.getenv("GITHUB_ACTOR")
                password = System.getenv("GITHUB_TOKEN")
            }
        }
        // Local staging directory: the release workflow signs it and uploads a bundle to Maven Central
        maven {
            name = "staging"
            url = uri(layout.buildDirectory.dir("staging-repo"))
        }
    }
}
